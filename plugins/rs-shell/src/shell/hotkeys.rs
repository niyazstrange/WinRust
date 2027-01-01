use super::*;

/// Whether a hotkey slot whose last *accepted* shortcut is `applied` must try `want` again (`false` = the system already
/// holds that shortcut). `applied` is what `RegisterHotKey` accepted, never merely what was requested: when the overlay
/// starts next to an Explorer that is still the shell, Explorer holds Win+D and Win+E, so `RegisterHotKey` fails with
/// ERROR_HOTKEY_ALREADY_REGISTERED (1409, seen on Windows 11 26300). The overlay ends Explorer shortly after, so the 30 s
/// timer has to try again instead of treating the failed call as done (#1829).
pub(crate) fn wants_hotkey(applied: u32, want: u32) -> bool {
    applied != want
}

/// The state to keep after one try: the shortcut the system accepted (`ok`), else the one applied before, so the next
/// tick retries. A disabled shortcut needs no `RegisterHotKey` call and counts as accepted.
pub(crate) fn hotkey_applied(applied: u32, want: u32, ok: bool) -> u32 {
    if ok { want } else { applied }
}

/// Show desktop (default Win+D) and the file manager (Win+E) for sessions where Explorer is not the shell; the keys are the
/// configurable ones (rust-shortcuts) and follow a change at once. Never returns.
pub(crate) fn hotkey_loop() {
    use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
    use winrust_common::shortcuts::{self as sc, Action};
    use windows_sys::Win32::{Foundation::{LPARAM, WPARAM, HWND as H}, System::LibraryLoader::GetModuleHandleW, UI::Input::KeyboardAndMouse::UnregisterHotKey};
    // what the system accepted per slot, not what was asked for: a failed RegisterHotKey stays pending and is retried on the
    // 30 s timer (once per slot per tick, no faster) until Explorer has let go of Win+D / Win+E
    static APPLIED: [AtomicU32; 2] = [const { AtomicU32::new(NEVER_APPLIED) }; 2];
    unsafe extern "system" fn proc(h: H, m: u32, w: WPARAM, l: LPARAM) -> isize {
        if m == winrust_common::shortcuts::msg() || m == WM_TIMER {
            winrust_common::shortcuts::reload();
            unsafe { sync(h) };
            return 0;
        }
        unsafe { DefWindowProcW(h, m, w, l) }
    }
    unsafe fn sync(h: H) {
        for (idx, (id, a)) in [(1, Action::ShellShowDesktop), (2, Action::ShellOpenFiles)].into_iter().enumerate() {
            let s = sc::get(a);
            let want = s.pack();
            let applied = APPLIED[idx].load(Relaxed);
            if !wants_hotkey(applied, want) {
                continue;
            }
            unsafe { UnregisterHotKey(h, id) };
            // a disabled shortcut needs no call; one still held elsewhere (Explorer while it is the shell) fails and is retried
            let ok = s.is_none() || unsafe { RegisterHotKey(h, id, s.mods | MOD_NOREPEAT, s.vk) } != 0;
            APPLIED[idx].store(hotkey_applied(applied, want, ok), Relaxed);
        }
    }
    unsafe {
        // a top-level window of our own: only those get the "shortcuts changed" broadcast
        let hi = GetModuleHandleW(ptr::null());
        let cls: Vec<u16> = "rs_shell_msg\0".encode_utf16().collect();
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(proc), hInstance: hi, lpszClassName: cls.as_ptr(), ..std::mem::zeroed() });
        let win = CreateWindowExW(WS_EX_TOOLWINDOW, cls.as_ptr(), ptr::null(), WS_POPUP, 0, 0, 0, 0, ptr::null_mut(), ptr::null_mut(), hi, ptr::null());
        winrust_common::shortcuts::allow_broadcast(win as _);
        SetTimer(win, 1, 30_000, None);
        sync(win);
        let mut m: MSG = std::mem::zeroed();
        while winrust_common::msg::next(&mut m) {
            match (m.message == WM_HOTKEY).then_some(m.wParam) {
                Some(1) => winrust_common::desktop::toggle_shortcut(), // primary-only when the user opted in
                Some(2) => {
                    let fm = find_explorer_exe().unwrap_or_else(|| PathBuf::from(winrust_common::launch::windows_dir()).join("explorer.exe"));
                    let _ = winrust_common::launch::executable_args(&fm, &[]);
                }
                _ => { TranslateMessage(&m); DispatchMessageW(&m); }
            }
        }
    }
}
