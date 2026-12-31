use super::*;

// A read-only probe between the wheel and WM_PAINT must not evict the rows or the retained frame.
pub(super) fn quiet(msg: u32, wp: WPARAM) -> bool {
    matches!(msg, WM_NULL | WM_GETTEXT | WM_GETTEXTLENGTH | WM_GETICON | WM_PRINT | WM_PRINTCLIENT |
        WM_PAINT | WM_ERASEBKGND | WM_MOUSEMOVE | WM_MOUSELEAVE | WM_MOUSEWHEEL | WM_SETCURSOR |
        WM_CTLCOLOREDIT | frame::WM_ANIM_TICK) || (msg == WM_TIMER && (wp == 4 || wp == FILL_TIMER))
}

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn probes_preserve_the_frame_but_data_and_layout_changes_do_not() {
        for msg in [WM_MOUSEWHEEL, WM_GETTEXT, WM_GETTEXTLENGTH, WM_NULL, WM_GETICON,
                    WM_PRINT, WM_PRINTCLIENT, WM_PAINT, frame::WM_ANIM_TICK] {
            assert!(quiet(msg, 0));
        }
        for msg in [WM_COMMAND, WM_SIZE, WM_SETTINGCHANGE, WM_DISPLAYCHANGE, WM_DPICHANGED, WM_TIMER] {
            assert!(!quiet(msg, 2));
        }
    }
}
