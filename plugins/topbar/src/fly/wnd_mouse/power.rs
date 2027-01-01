use super::*;

/// Opens the menu of a power button of Start over the click at `at`: beside the bar of the monitor Start is on.
pub(super) unsafe fn power_menu_at(hw: HWND, mut at: POINT, open: impl FnOnce(i32)) {
    let monitor = MonitorFromWindow(hw, MONITOR_DEFAULTTONEAREST);
    let bar = crate::second::bars().into_iter().map(|(b, _)| b).find(|&b| !crate::second::is_extra(b) && MonitorFromWindow(b, MONITOR_DEFAULTTONEAREST) == monitor);
    match bar {
        Some(bar) => {
            crate::second::at_monitor(bar, || ClientToScreen(hw, &mut at));
            let anchor = if vert() { at.y } else { at.x };
            open(anchor);
            move_menu(anchor, bar, at_top());
        }
        None => {
            ClientToScreen(hw, &mut at);
            open(if vert() { at.y } else { at.x });
        }
    }
}
