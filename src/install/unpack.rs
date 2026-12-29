use super::*;

/// Update without rebuilding the launcher: from a cargo `target\release` build an exe in the repository's `payload\`
/// wins over the embedded copy (two levels up). Only that layout is trusted: a `payload\` next to the launcher could
/// be a user's Downloads folder, and an installer started from there must never unpack the user's exes into Program
/// Files and SYSTEM tasks.
pub(crate) fn disk_payload() -> Option<PathBuf> {
    let exe = env::current_exe().ok()?;
    let d = exe.parent()?;
    d.ends_with(r"target\release").then(|| d.join(r"..\..\payload")).filter(|p| p.is_dir())
}

/// Unpacks the `need`ed bundled plugins, runs `f` on them, deletes them. The folder is under
/// `%ProgramFiles%\WinRust` (admin-only writable), not %TEMP% and not the Program Files root: a user-level
/// process must not be able to swap an exe that is about to be installed as a SYSTEM task, and creating a
/// folder at the root needs create rights on the root itself, which debloat/AME tweaks and security
/// software often deny or mangle while the existing WinRust folder stays writable (#3657).
pub(crate) fn with_payload<T>(need: &[&str], f: impl FnOnce(&Path) -> Result<T, String>) -> Result<T, String> {
    let home = i18n::install::home();
    let home_existed = fs::symlink_metadata(&home).is_ok();
    fs::create_dir_all(&home).map_err(|e| format!("{}: {e}", home.display()))?;
    stage::require_plain(&home)?;
    stage::sweep_staging(&home, &program_files());
    let d = stage::fresh_dir(&home)?;
    let disk = disk_payload();
    let unpack = |n: &&str| -> Result<(), String> {
        let bytes = PAYLOAD.iter().find(|(m, _)| m == n).ok_or(tf!("нет {n} в сборке", "{n} is missing from the build", ar: "{n} مفقود من الإصدار", ja: "{n} がビルドに含まれていません", pt: "{n} não está na compilação", zh: "构建中缺少 {n}", es: "falta {n} en la compilación", de: "{n} fehlt im Build", fr: "{n} est absent de la compilation", tr: "Derlemede {n} eksik", tw: "組建中缺少 {n}", uk: "{n} відсутній у збірці", pl: "w kompilacji brakuje {n}"))?.1;
        match disk.as_ref().map(|p| p.join(n)).filter(|p| p.is_file()) {
            Some(src) => {
                log(&tf!("{n}: из {}", "{n}: from {}", ar: "{n}: من {}", ja: "{n}: {} から", pt: "{n}: de {}", zh: "{n}：来自 {}", es: "{n}: desde {}", de: "{n}: aus {}", fr: "{n} : depuis {}", tr: "{n}: buradan {}", tw: "{n}：來自 {}", uk: "{n}: з {}", pl: "{n}: z {}", src.display()));
                fs::copy(src, d.join(n)).map(|_| ())
            }
            None => fs::write(d.join(n), bytes),
        }
        .map_err(|e| tf!("распаковка {n}: {e}", "unpacking {n}: {e}", ar: "فك ضغط {n}: {e}", ja: "{n} を展開中: {e}", pt: "descompactando {n}: {e}", zh: "正在解压 {n}：{e}", es: "desempaquetando {n}: {e}", de: "Entpacken von {n}: {e}", fr: "décompression de {n} : {e}", tr: "çıkarılıyor {n}: {e}", tw: "正在解壓縮 {n}：{e}", uk: "розпакування {n}: {e}", pl: "rozpakowywanie {n}: {e}"))
    };
    let r = need.iter().try_for_each(unpack).and_then(|_| f(&d));
    stage::discard(&d);
    stage::discard_new_home(&home, home_existed);
    r
}
