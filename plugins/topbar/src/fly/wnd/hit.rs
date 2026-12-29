use super::*;

pub(in super::super) unsafe fn point_in_window(w: HWND, pt: POINT) -> bool {
    if w.is_null() || IsWindowVisible(w) == 0 {
        return false;
    }
    // MSLLHOOKSTRUCT.pt is in physical per-monitor coordinates; query GetWindowRect in PMv2 to match.
    let ctx = windows_sys::Win32::UI::HiDpi::SetThreadDpiAwarenessContext(-4isize as _);
    let mut r: RECT = zeroed();
    let ok = GetWindowRect(w, &mut r) != 0;
    windows_sys::Win32::UI::HiDpi::SetThreadDpiAwarenessContext(ctx);
    ok && pt.x >= r.left && pt.x < r.right && pt.y >= r.top && pt.y < r.bottom
}

pub(in super::super) unsafe fn point_in_any_bar(pt: POINT) -> bool {
    point_in_window(BAR.load(Relaxed) as HWND, pt)
        || crate::second::bars().into_iter().any(|(b, _)| point_in_window(b, pt))
}

pub(super) unsafe extern "system" fn nofg_mouse_hook(n: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if n >= 0 && l != 0 && matches!(w as u32, WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN) {
        let hw = FH.get();
        if hw.is_null() || FLY.get().is_none() || GetForegroundWindow() == hw {
            unfocused_unwatch();
        } else {
            let pt = (*(l as *const MSLLHOOKSTRUCT)).pt;
            if !point_in_window(hw, pt) && !point_in_any_bar(pt) {
                unfocused_unwatch();
                PostMessageW(hw, FLY_DISMISS, 0, 0);
            }
        }
    }
    CallNextHookEx(null_mut(), n, w, l)
}
