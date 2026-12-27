//! Smooth (`fursonek/smooth`, GPL-3.0): default x64 shell/bar in place of `topbar.exe`.
//! On ARM64 (where `smooth.exe` is not bundled) or when the user switches to classic mode,
//! `topbar.exe` is used instead.
use crate::*;

pub(crate) fn smooth_exe() -> PathBuf {
    bar_dir().join("smooth.exe")
}

pub(crate) fn smooth_mode_file() -> PathBuf {
    bar_dir().join("use-topbar.txt")
}

/// True when this binary carries `smooth.exe` (x64 builds; false on ARM64).
pub(crate) fn smooth_bundled() -> bool {
    PAYLOAD.iter().any(|(n, _)| *n == "smooth.exe")
}

/// True when the user explicitly chose classic WinRust `topbar.exe` in the installer settings.
pub(crate) fn classic_topbar_chosen() -> bool {
    fs::read_to_string(smooth_mode_file()).is_ok_and(|c| c.trim() == "1")
}

pub(crate) fn set_classic_topbar(v: bool) -> Result<(), String> {
    fs::create_dir_all(bar_dir())
        .and_then(|_| fs::write(smooth_mode_file(), format!("{}\n", v as u8)))
        .map_err(|e| e.to_string())
}

/// True when Smooth should be installed/run as the active bar.
pub(crate) fn use_smooth() -> bool {
    smooth_bundled() && !classic_topbar_chosen()
}

/// True when either Smooth or classic `topbar.exe` is installed.
pub(crate) fn bar_installed() -> bool {
    smooth_exe().is_file() || bar_dir().join("topbar.exe").is_file()
}

/// Gracefully quits a running `smooth.exe` (as the signed-in user so it finds `%LOCALAPPDATA%\Smooth\taskbar.txt`),
/// kills any leftover process, and runs `--restore` as the user so the Windows taskbar is never left hidden.
pub(crate) fn smooth_stop_exe(exe: &Path) {
    if exe.is_file() && !winrust_common::proc::pids("smooth.exe").is_empty() {
        let _ = winrust_common::launch::executable_args(exe, &["--quit"]);
        for _ in 0..20 {
            if winrust_common::proc::pids("smooth.exe").is_empty() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(200));
        }
    }
    if !winrust_common::proc::pids("smooth.exe").is_empty() {
        let _ = run("taskkill", &["/f", "/im", "smooth.exe"]);
    }
    if exe.is_file() && winrust_common::launch::executable_args(exe, &["--restore"]) {
        std::thread::sleep(std::time::Duration::from_millis(1200));
    }
}

/// Removes Smooth's autostart entries and restores the Windows taskbar if Smooth was running.
pub(crate) fn smooth_cleanup_before_uninstall() {
    let _ = run("reg", &["delete", RUN_KEY, "/v", "smooth", "/f"]);
    let _ = crate::task::delete("smooth");
    smooth_stop_exe(&smooth_exe());
}

/// Stops classic `topbar.exe` and `reshell.exe` so their watchdog does not conflict with Smooth.
fn stop_classic_bar() {
    let _ = run("reg", &["delete", RUN_KEY, "/v", "topbar", "/f"]);
    let _ = crate::task::delete("topbar");
    let _ = run("reg", &["delete", RUN_KEY, "/v", "reshell", "/f"]);
    let _ = crate::task::delete("reshell");
    for proc_name in ["reshell.exe", "topbar.exe", "oxid-settings.exe", "rusty-lyrics.exe", "view-bar-spotify.exe"] {
        let _ = run("taskkill", &["/f", "/im", proc_name]);
    }
    let old = bar_dir().join("topbar.exe");
    if old.is_file() {
        let _ = run(&old.to_string_lossy(), &["--restore"]);
    }
}

/// Writes `[general]\nupdates = false` in the signed-in user's `%LOCALAPPDATA%\Smooth\config.toml`
/// so all updates come exclusively from `niyazstrange/WinRust` Releases.
pub(crate) fn disable_smooth_updates() {
    let Some(local_appdata) = user_local_appdata() else { return };
    let dir = local_appdata.join("Smooth");
    let cfg = dir.join("config.toml");
    let res = winrust_common::launch::as_user(|| -> Result<(), String> {
        fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        let current = match fs::read_to_string(&cfg) {
            Ok(s) => s,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(e) => return Err(format!("{}: {e}", cfg.display())),
        };
        let next = disable_updates_toml(&current);
        if next != current {
            let tmp = dir.join("config.toml.winrust-tmp");
            fs::write(&tmp, next.as_bytes()).map_err(|e| format!("{}: {e}", tmp.display()))?;
            if let Err(e) = fs::rename(&tmp, &cfg) {
                let _ = fs::remove_file(&tmp);
                fs::write(&cfg, next.as_bytes()).map_err(|e2| format!("{}: {e} / {e2}", cfg.display()))?;
            }
        }
        Ok(())
    });
    if let Some(r) = res {
        soft("smooth config.toml", r);
    }
}

/// Installs `smooth.exe` (unelevated logon task; Run key fallback) alongside dormant `topbar.exe` fallback.
pub(crate) fn smooth_install() -> Result<(), String> {
    with_payload(&["smooth.exe", "topbar.exe", "rs-du.exe"], |d| {
        fs::create_dir_all(bar_dir()).map_err(|e| e.to_string())?;
        stop_classic_bar();
        let dst = smooth_exe();
        smooth_stop_exe(&dst);
        put(&d.join("smooth.exe"), &dst)?;
        // Kept dormant so switching to classic topbar in the gear panel works without re-downloading.
        put(&d.join("topbar.exe"), &bar_dir().join("topbar.exe"))?;
        fs::create_dir_all(tm_dir()).map_err(|e| e.to_string())?;
        put(&d.join("rs-du.exe"), &tm_dir().join("rs-du.exe"))?;
        soft("use-topbar.txt", set_classic_topbar(false));
        disable_smooth_updates();
        // Smooth is designed to run unelevated (no admin rights needed, drag-and-drop works across normal apps).
        if user_task("smooth", &dst, "", false, crate::task::When::Logon).is_ok() && crate::task::run("smooth").is_ok() {
            let _ = run("reg", &["delete", RUN_KEY, "/v", "smooth", "/f"]);
        } else {
            WARN.lock().unwrap().push(t!(
                "задача smooth не создана: запуск через Run",
                "smooth task was not created: it starts via Run",
                tw: "未建立 smooth 排程工作：它將透過 Run 機碼啟動",
                uk: "завдання smooth не створено: запуск через Run",
                es: "no se creó la tarea smooth: se inicia mediante Run"
            ).into());
            run("reg", &["add", RUN_KEY, "/v", "smooth", "/t", "REG_SZ", "/d", &format!("\"{}\"", dst.display()), "/f"])?;
            let _ = winrust_common::launch::program(&dst.to_string_lossy());
        }
        soft(t!(
            "профиль PowerShell не записан",
            "PowerShell profile was not written",
            ar: "لم يُكتب ملف تعريف PowerShell",
            ja: "PowerShell プロファイルを書き込めませんでした",
            pt: "o perfil do PowerShell não foi gravado",
            zh: "PowerShell 配置文件未写入",
            es: "no se escribió el perfil de PowerShell",
            de: "Das PowerShell-Profil wurde nicht geschrieben",
            fr: "le profil PowerShell n’a pas été écrit",
            tr: "PowerShell profili yazılamadı",
            tw: "未寫入 PowerShell 設定檔",
            uk: "профіль PowerShell не записано"
        ), profile_install());
        Ok(())
    })
}
