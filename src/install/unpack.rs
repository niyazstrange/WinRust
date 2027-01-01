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
        let bytes = PAYLOAD.iter().find(|(m, _)| m == n).ok_or(trf!("installer.is_missing_from_the_build", n = n))?.1;
        match disk.as_ref().map(|p| p.join(n)).filter(|p| p.is_file()) {
            Some(src) => {
                log(&trf!("installer.from", src.display(), n = n));
                fs::copy(src, d.join(n)).map(|_| ())
            }
            None => fs::write(d.join(n), bytes),
        }
        .map_err(|e| trf!("installer.unpacking", e = e, n = n))
    };
    let r = need.iter().try_for_each(unpack).and_then(|_| f(&d));
    stage::discard(&d);
    stage::discard_new_home(&home, home_existed);
    r
}
