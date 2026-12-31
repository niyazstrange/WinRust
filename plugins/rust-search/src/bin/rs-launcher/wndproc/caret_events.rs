use super::*;

pub(super) unsafe fn update(h: HWND, m: u32, lp: LPARAM) -> bool {
    match m {
        WM_SETCURSOR if lp & 0xffff == HTCLIENT as isize && caret::text_pointer(h) => return true,
        WM_KILLFOCUS => {
            KillTimer(h, T_CARET);
            st(|s| s.caret = false);
            InvalidateRect(h, null(), 0);
        }
        WM_SETFOCUS | WM_CHAR | WM_KEYDOWN | WM_LBUTTONDOWN | WM_LBUTTONDBLCLK
            | WM_IME_COMPOSITION | WM_SETTINGCHANGE if IsWindowVisible(h) != 0 && GetFocus() == h => caret::restart(h),
        _ => {}
    }
    false
}
