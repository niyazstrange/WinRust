use super::*;

pub(super) unsafe fn refresh(hwnd: HWND, msg: u32) {
    unsafe {
        if !matches!(msg, WM_SETTINGCHANGE | WM_THEMECHANGED | WM_DWMCOLORIZATIONCOLORCHANGED) { return; }
        // A broadcast can be reentrant while Settings itself is changing a preference.
        let changed = APP.with(|state| {
            let Ok(mut app) = state.try_borrow_mut() else { return false };
            let changed = winrust_common::style::desktop::refresh() | winrust_common::style::refresh_windows_look();
            if changed { app.fonts_dpi = 0; }
            changed
        });
        if changed {
            draw::refresh_fonts();
            frame(hwnd);
            InvalidateRect(hwnd, null(), 0);
        }
    }
}
