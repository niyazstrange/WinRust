use super::*;

/// Use the active shell's window for both the desktop handoff and the process exit handle.
pub(crate) fn bar_hwnd() -> HWND {
    let class = if crate::overlay_boot::smooth_mode() { "SmoothShellHost" } else { "topbar" };
    unsafe { FindWindowW(wide(class).as_ptr(), std::ptr::null()) }
}

pub(crate) fn bar_up() -> bool { !bar_hwnd().is_null() }

/// During startup Smooth's host may not exist yet. Ignore other desktop sessions.
pub(crate) fn bar_running() -> bool {
    if crate::overlay_boot::smooth_mode() {
        return winrust_common::proc::pids("smooth.exe").into_iter().any(crate::autostart::same_session);
    }
    mutex_held(r"Local\topbar-single")
}

fn mutex_held(name: &str) -> bool {
    use windows_sys::Win32::{Foundation::{CloseHandle, ERROR_ACCESS_DENIED, GetLastError}, System::Threading::{OpenMutexW, SYNCHRONIZATION_SYNCHRONIZE}};
    unsafe {
        let h = OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, 0, wide(name).as_ptr());
        if h.is_null() { return GetLastError() == ERROR_ACCESS_DENIED; } // an elevated bar may refuse us, but it is there
        CloseHandle(h);
        true
    }
}
