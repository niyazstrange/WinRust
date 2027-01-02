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

/// Resolves the signed-in user's profile path reliably even when `session_donors()` returns empty (e.g. Windows Sandbox).
pub(crate) fn user_profile_fallback() -> Option<PathBuf> {
    if let Some(p) = winrust_common::launch::user_profile() {
        return Some(p);
    }
    let sid = task_sid();
    if i18n::reg::valid_sid(&sid) {
        let key = format!(r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\ProfileList\{sid}");
        if let Some(p) = i18n::reg::get_text(&key, "ProfileImagePath").filter(|s| !s.is_empty()) {
            return Some(PathBuf::from(p));
        }
    }
    if env::var_os(i18n::reg::SID_ENV).is_none() {
        return env::var_os("USERPROFILE").map(PathBuf::from);
    }
    None
}

fn smooth_config_targets() -> Vec<PathBuf> {
    let mut paths = Vec::new();
    let mut push = |p: PathBuf| {
        if !paths.iter().any(|existing: &PathBuf| existing.to_string_lossy().eq_ignore_ascii_case(&p.to_string_lossy())) {
            paths.push(p);
        }
    };
    if let Some(p) = user_profile_fallback() {
        push(p.join(r"AppData\Local\Smooth\config.toml"));
    }
    if env::var_os(i18n::reg::SID_ENV).is_none() {
        if let Some(la) = env::var_os("LOCALAPPDATA") {
            push(PathBuf::from(la).join(r"Smooth\config.toml"));
        }
    }
    paths
}

fn write_smooth_config_file(cfg: &Path, next: &str, fresh: bool) -> Result<(), String> {
    let dir = cfg.parent().ok_or_else(|| format!("{}: missing parent", cfg.display()))?;
    fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    if fresh {
        // Do not replace a profile created by Smooth after the initial read.
        use std::io::Write;
        fs::File::create_new(cfg).and_then(|mut f| f.write_all(next.as_bytes())).map_err(|e| format!("{}: {e}", cfg.display()))?;
    } else {
        let tmp = cfg.with_extension("toml.winrust-tmp");
        fs::write(&tmp, next.as_bytes()).map_err(|e| format!("{}: {e}", tmp.display()))?;
        fs::rename(&tmp, cfg).map_err(|e| format!("{}: {e}", cfg.display()))?;
    }
    let verify = fs::read_to_string(cfg).map_err(|e| format!("verify {}: {e}", cfg.display()))?;
    if verify != next { return Err(format!("verify {}: contents changed", cfg.display())); }
    if fresh && !has_general_updates_false(&verify) {
        return Err(format!("verify {}: missing [general] updates = false", cfg.display()));
    }
    Ok(())
}

/// Seed a missing profile. Existing profiles only participate in explicit Explorer pin changes.
pub(crate) fn sync_smooth_config(explorer_pin: Option<&Path>, restore_explorer_pin: bool) {
    configure_smooth(explorer_pin, restore_explorer_pin, false);
}

fn configure_smooth(explorer_pin: Option<&Path>, restore_explorer_pin: bool, first_install: bool) {
    let targets = smooth_config_targets();
    if targets.is_empty() {
        soft("smooth config.toml", Err("could not resolve user LOCALAPPDATA for Smooth config.toml".into()));
        return;
    }
    let ntfs_installed = prog_dir().join("rs.exe").is_file();
    for cfg in targets {
        let apply = || -> Result<(), String> {
            let current = match fs::read_to_string(&cfg) {
                Ok(s) => Some(s),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound && restore_explorer_pin => return Ok(()),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
                Err(e) => return Err(format!("{}: {e}", cfg.display())),
            };
            let mut next = smooth_defaults(current.as_deref(), ntfs_installed, first_install);
            if let Some(exe) = explorer_pin {
                next = retarget_bar_pins_toml(&next, &exe.to_string_lossy());
            } else if restore_explorer_pin {
                next = restore_bar_pins_toml(&next);
            }
            if current.as_deref() == Some(next.as_str()) { return Ok(()); }
            write_smooth_config_file(&cfg, &next, current.is_none())
        };
        let res = match winrust_common::launch::as_user(apply) {
            Some(Ok(())) => Ok(()),
            Some(Err(e)) => {
                log(&format!("smooth config.toml: as_user failed for {} ({e}), retrying directly", cfg.display()));
                apply()
            }
            None => {
                log(&format!("smooth config.toml: no user token for {}, writing directly", cfg.display()));
                apply()
            }
        };
        match res {
            Ok(()) => log(&format!("smooth config.toml checked: {} (ntfs_installed={ntfs_installed})", cfg.display())),
            Err(e) => soft("smooth config.toml", Err(e)),
        }
    }
}

/// Apply installer defaults once without changing a saved update or search preference.
pub(crate) fn initialize_smooth_config() {
    sync_smooth_config(None, false);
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

/// Removes Smooth's autostart entries, restores pinned `File Explorer.lnk`, and restores the Windows taskbar.
pub(crate) fn smooth_cleanup_before_uninstall() {
    let _ = run("reg", &["delete", RUN_KEY, "/v", "smooth", "/f"]);
    let _ = crate::task::delete("smooth");
    smooth_stop_exe(&smooth_exe());
    restore_smooth_explorer_pin();
}

/// Stops classic `topbar.exe` and `reshell.exe` so their watchdog does not conflict with Smooth.
fn stop_classic_bar(cleanup: &Path) {
    let _ = run("reg", &["delete", RUN_KEY, "/v", "topbar", "/f"]);
    let _ = crate::task::delete("topbar");
    let _ = run("reg", &["delete", RUN_KEY, "/v", "reshell", "/f"]);
    let _ = crate::task::delete("reshell");
    for proc_name in ["reshell.exe", "topbar.exe", "oxid-settings.exe", "rusty-lyrics.exe", "view-bar-spotify.exe"] {
        let _ = run("taskkill", &["/f", "/im", proc_name]);
    }
    // Use the staged binary: an older installed Topbar only knows full shell recovery.
    if bar_dir().join("topbar.exe").is_file() {
        soft("topbar cleanup", run(&cleanup.to_string_lossy(), &["--restore-existing"]));
    }
}

/// Installs `smooth.exe` (unelevated logon task; Run key fallback) alongside dormant `topbar.exe` fallback.
pub(crate) fn smooth_install() -> Result<(), String> {
    start_smooth(prepare_smooth(false)?);
    Ok(())
}

/// Register logon during the journalled step, but leave first launch to the batch.
pub(super) fn prepare_smooth(first_install: bool) -> Result<bool, String> {
    with_payload(&["smooth.exe", "topbar.exe", "rs-du.exe"], |d| {
        fs::create_dir_all(bar_dir()).map_err(|e| e.to_string())?;
        stop_classic_bar(&d.join("topbar.exe"));
        let dst = smooth_exe();
        smooth_stop_exe(&dst);
        put(&d.join("smooth.exe"), &dst)?;
        // Kept dormant so switching to classic topbar in the gear panel works without re-downloading.
        put(&d.join("topbar.exe"), &bar_dir().join("topbar.exe"))?;
        fs::create_dir_all(tm_dir()).map_err(|e| e.to_string())?;
        put(&d.join("rs-du.exe"), &tm_dir().join("rs-du.exe"))?;
        soft("use-topbar.txt", set_classic_topbar(false));
        // Pin sync can seed a missing config too. Only installation may request the guide.
        configure_smooth(None, false, first_install);
        sync_smooth_explorer_pin(false);
        // Smooth is designed to run unelevated (no admin rights needed, drag-and-drop works across normal apps).
        let task = user_task("smooth", &dst, "", false, crate::task::When::Logon).is_ok();
        if task {
            let _ = run("reg", &["delete", RUN_KEY, "/v", "smooth", "/f"]);
        } else {
            WARN.lock().unwrap().push(t!(
                "задача smooth не создана: запуск через Run",
                "smooth task was not created: it starts via Run",
                zh: "未创建 smooth 计划任务，将通过 Run 注册表项启动",
                tw: "未建立 smooth 排程工作：它將透過 Run 機碼啟動",
                uk: "завдання smooth не створено: запуск через Run",
                es: "no se creó la tarea smooth: se inicia mediante Run"
            ).into());
            run("reg", &["add", RUN_KEY, "/v", "smooth", "/t", "REG_SZ", "/d", &format!("\"{}\"", dst.display()), "/f"])?;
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
        Ok(task)
    })
}

pub(super) fn start_smooth(task: bool) {
    if task && crate::task::run("smooth").is_ok() {
        return;
    }
    let dst = smooth_exe();
    if task {
        // Registration succeeded but Task Scheduler refused to start the bar.
        soft("smooth Run", run("reg", &["add", RUN_KEY, "/v", "smooth", "/t", "REG_SZ", "/d", &format!("\"{}\"", dst.display()), "/f"]));
    }
    if !winrust_common::launch::executable_args(&dst, &[]) {
        log("smooth: interactive launch failed, logon startup remains registered");
    }
}
