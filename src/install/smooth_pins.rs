//! Retargets Windows' pinned `File Explorer.lnk` (read by Smooth via `Taskband\Favorites`)
//! to `rust-explorer.exe` / `rs-files.exe` while backing it up byte-for-byte so uninstall
//! restores the exact original shortcut.
use crate::*;

/// Active WinRust file manager executable, preferring the shell-replacement install over standalone.
pub(crate) fn preferred_explorer_exe() -> Option<PathBuf> {
    let rx = rx_dir().join("rust-explorer.exe");
    if rx.is_file() {
        return Some(rx);
    }
    let standalone = files_dir().join(FILES_EXE);
    if standalone.is_file() {
        return Some(standalone);
    }
    None
}

fn explorer_lnk_backup() -> PathBuf {
    program_data().join(r"plugin-launcher\FileExplorer.lnk.bak")
}

fn is_reparse_point(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_symlink())
}

fn taskbar_explorer_lnk() -> Option<PathBuf> {
    let roaming = user_profile_fallback().map(|p| p.join(r"AppData\Roaming"))?;
    Some(roaming.join(r"Microsoft\Internet Explorer\Quick Launch\User Pinned\TaskBar\File Explorer.lnk"))
}

fn ps_quote(s: &str) -> String {
    s.replace('\'', "''")
}

fn rewrite_shortcut_in_place(lnk: &Path, target: &Path) -> Result<(), String> {
    if is_reparse_point(lnk) {
        return Err(format!("{}: refusing to follow symlink/reparse point", lnk.display()));
    }
    let parent = target.parent().map(|p| p.display().to_string()).unwrap_or_default();
    let script = format!(
        "$ErrorActionPreference='Stop'; $l='{}'; $t='{}'; $w='{}'; $s=(New-Object -ComObject WScript.Shell).CreateShortcut($l); $s.TargetPath=$t; $s.Arguments=''; $s.WorkingDirectory=$w; $s.IconLocation=($t + ',0'); $s.Save()",
        ps_quote(&lnk.to_string_lossy()),
        ps_quote(&target.to_string_lossy()),
        ps_quote(&parent),
    );
    let r = winrust_common::launch::as_user(|| run("powershell", &["-NoProfile", "-Command", &script]));
    match r {
        Some(Ok(())) => Ok(()),
        Some(Err(e)) => {
            log(&format!("smooth-pin: as_user rewrite failed ({e}), retrying directly"));
            run("powershell", &["-NoProfile", "-Command", &script])
        }
        None => run("powershell", &["-NoProfile", "-Command", &script]),
    }
}

/// Restores the original `File Explorer.lnk` backup byte-for-byte (if present) and restores Smooth `[bar] pins`.
pub(crate) fn restore_smooth_explorer_pin() {
    let bak = explorer_lnk_backup();
    if bak.is_file() {
        if let Some(lnk) = taskbar_explorer_lnk() {
            if !is_reparse_point(&lnk) {
                let copy_res = winrust_common::launch::as_user(|| fs::copy(&bak, &lnk).map(|_| ()).map_err(|e| format!("{}: {e}", lnk.display())));
                let ok = match copy_res {
                    Some(Ok(())) => Ok(()),
                    Some(Err(_)) | None => fs::copy(&bak, &lnk).map(|_| ()).map_err(|e| format!("{}: {e}", lnk.display())),
                };
                match ok {
                    Ok(()) => {
                        let _ = fs::remove_file(&bak);
                        log(&format!("smooth-pin: restored original {}", lnk.display()));
                    }
                    Err(e) => soft("restore File Explorer.lnk", Err(e)),
                }
            }
        }
    }
    sync_smooth_config(None, true);
}

/// Keeps Smooth's pinned File Explorer taskbar icon pointing at WinRust's explorer when both Smooth
/// and `rust-explorer` (or `rust-explorer-app`) are installed; restores the original shortcut otherwise.
pub(crate) fn sync_smooth_explorer_pin(restart_smooth: bool) {
    let smooth_active = smooth_exe().is_file() && !classic_topbar_chosen();
    let target = if smooth_active { preferred_explorer_exe() } else { None };
    let mut changed = false;

    if let Some(exe) = target {
        if let Some(lnk) = taskbar_explorer_lnk() {
            if lnk.is_file() && !is_reparse_point(&lnk) {
                let bak = explorer_lnk_backup();
                if !bak.is_file() {
                    if let Some(dir) = bak.parent() {
                        let _ = fs::create_dir_all(dir);
                    }
                    if let Err(e) = fs::copy(&lnk, &bak) {
                        soft("backup File Explorer.lnk", Err(format!("{}: {e}", bak.display())));
                    } else {
                        log(&format!("smooth-pin: backed up {} -> {}", lnk.display(), bak.display()));
                    }
                }
                if bak.is_file() {
                    match rewrite_shortcut_in_place(&lnk, &exe) {
                        Ok(()) => {
                            changed = true;
                            log(&format!("smooth-pin: retargeted {} -> {}", lnk.display(), exe.display()));
                        }
                        Err(e) => soft("retarget File Explorer.lnk", Err(e)),
                    }
                }
            }
        }
        sync_smooth_config(Some(&exe), false);
    } else {
        if explorer_lnk_backup().is_file() {
            changed = true;
        }
        restore_smooth_explorer_pin();
    }

    if restart_smooth && changed && smooth_active && !winrust_common::proc::pids("smooth.exe").is_empty() {
        let exe = smooth_exe();
        smooth_stop_exe(&exe);
        if crate::task::run("smooth").is_err() {
            let _ = winrust_common::launch::program(&exe.to_string_lossy());
        }
    }
}
