use super::*;

// A read-only probe between the wheel and WM_PAINT must not evict the rows or the retained frame.
pub(super) fn quiet(msg: u32, wp: WPARAM) -> bool {
    matches!(msg, WM_NULL | WM_GETTEXT | WM_GETTEXTLENGTH | WM_GETICON | WM_PRINT | WM_PRINTCLIENT |
        WM_PAINT | WM_ERASEBKGND | WM_MOUSEMOVE | WM_MOUSELEAVE | WM_MOUSEWHEEL | WM_SETCURSOR |
        WM_CTLCOLOREDIT | frame::WM_ANIM_TICK) || (msg == WM_TIMER && (wp == 4 || wp == FILL_TIMER))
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
