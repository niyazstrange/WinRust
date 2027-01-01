use super::*;

/// Posts EXPLORER_GONE to the bar when the process that owns explorer's taskbar `tray` ends (crash, killed, signed out).
pub(in super::super) unsafe fn watch_explorer(bar: HWND, tray: HWND) {
    let pid = if tray.is_null() { 0 } else { window_pid(tray) };
    if pid == 0 || WATCHED.replace(pid) == pid {
        return;
    }
    use windows_sys::Win32::System::Threading::{INFINITE, PROCESS_SYNCHRONIZE, WaitForSingleObject};
    let p = OpenProcess(PROCESS_SYNCHRONIZE, 0, pid);
    if p.is_null() {
        return;
    }
    let (p, bar) = (p as usize, bar as usize);
    let started = crate::shared::spawn(move || unsafe {
        WaitForSingleObject(p as HANDLE, INFINITE);
        CloseHandle(p as HANDLE);
        PostMessageW(bar as HWND, EXPLORER_GONE, 0, 0);
    });
    if !started {
        CloseHandle(p as HANDLE);
        WATCHED.set(0); // tried again on the next look
    }
}

/// Explorer's process ended, and Winlogon starts a new one at once. That one becomes the shell only in part when it finds
/// our Shell_TrayWnd before its own: windows opened from then on got no virtual desktop (GetWindowDesktopId failed with
/// TYPE_E_ELEMENTNOTFOUND) and showed on every desktop. Like at sign-in (wait_for_explorer), the host is gone until the new
/// Explorer is the shell with its taskbar up, or 15 s have passed; at once when no Explorer is coming (rs-shell lent it).
pub(in super::super) unsafe fn explorer_gone(bar: HWND) {
    if CLOSING.load(Relaxed) {
        return;
    }
    WATCHED.set(0);
    argus::release(bar);
    let host = HOST.replace(null_mut());
    HOST_HWND.store(0, Relaxed);
    if host.is_null() {
        return;
    }
    DestroyWindow(host); // and its TrayNotifyWnd child
    NOTIFY.set(null_mut());
    HOST_RECT.set(None);
    NOTIFY_RECT.set(None);
    appbar::clear();
    if !winrust_common::settings::explorer_comes() {
        crate::startup::ensure_hide_minimized();
        crate::startup::claim_taskman(bar);
        create_host();
        announce();
        return;
    }
    HOST_WAIT.set((now_ms() + 15_000, false));
    SetTimer(bar, HOST_TIMER, 500, None);
}

/// HOST_TIMER: the host comes back once the new Explorer was ready on two ticks in a row (it may still be starting up when
/// its taskbar appears), and the apps register their icons with us again.
pub(in super::super) unsafe fn host_back(bar: HWND) {
    if CLOSING.load(Relaxed) {
        KillTimer(bar, HOST_TIMER);
        return;
    }
    let (due, was) = HOST_WAIT.get();
    let ready = winrust_common::settings::explorer_ready();
    HOST_WAIT.set((due, ready));
    if !(ready && was) && now_ms() < due {
        return;
    }
    KillTimer(bar, HOST_TIMER);
    if !ready {
        crate::startup::ensure_hide_minimized();
        crate::startup::claim_taskman(bar);
    }
    create_host();
    announce();
}
