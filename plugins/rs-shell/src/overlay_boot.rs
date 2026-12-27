//! Startup guards for `overlay()`: one watchdog per session, and the elevated topbar started through its task.

use crate::shell::{bar_up, find_exe, log, wide};
use crate::{NO_WINDOW, quiet};
use std::os::windows::process::CommandExt;

/// One overlay per session: started fast from the user's Run key at logon, while the "rs-overlay" scheduled task
/// (LogonTrigger can lag by 30-60 s) and manual restarts would otherwise run a second watchdog over the same desktop.
pub(crate) fn claim_overlay_singleton() -> bool {
    use std::sync::OnceLock;
    use windows_sys::Win32::{
        Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, GetLastError},
        System::Threading::CreateMutexW,
    };
    static HELD: OnceLock<isize> = OnceLock::new();
    if HELD.get().is_some() { return true; }
    unsafe {
        let h = CreateMutexW(std::ptr::null(), 1, wide("Local\\WinRustRsShellOverlay").as_ptr());
        if h.is_null() { return true; } // cannot create mutex: never block the shell itself from starting
        if GetLastError() == ERROR_ALREADY_EXISTS {
            CloseHandle(h);
            return false;
        }
        let _ = HELD.set(h as isize); // keep the mutex handle open for the life of this process
        true
    }
}

/// True when `smooth.exe` is installed and classic `topbar.exe` was not selected.
pub(crate) fn smooth_mode() -> bool {
    let dir = crate::shell::program_files().join("topbar");
    dir.join("smooth.exe").is_file() && !std::fs::read_to_string(dir.join("use-topbar.txt")).is_ok_and(|c| c.trim() == "1")
}

pub(crate) fn active_bar_exe() -> &'static str {
    if smooth_mode() { "smooth.exe" } else { "topbar.exe" }
}

/// Starts the active bar via its registered scheduled task (Smooth runs unelevated; classic topbar runs elevated).
pub(crate) fn start_topbar_fast() {
    if bar_up() { return; }
    let (task, exe) = if smooth_mode() { ("smooth", "smooth.exe") } else { ("topbar", "topbar.exe") };
    let task_ok = quiet("schtasks.exe").args(["/Run", "/TN", task]).creation_flags(NO_WINDOW).status().map(|s| s.success()).unwrap_or(false);
    log(&format!("{task} scheduled task run -> {task_ok}"));
    if !task_ok && !bar_up() {
        log(&format!("{exe} spawn -> {:?}", quiet(find_exe(exe)).spawn().map(|_| ())));
    }
}
