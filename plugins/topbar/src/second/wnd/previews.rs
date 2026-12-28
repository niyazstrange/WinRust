use super::*;

pub(super) fn preview_target(hwnd: HWND, (on, hit): (HWND, i32)) -> Option<i32> {
    (on == hwnd && hit > 0).then_some(hit) // Start is 0 and tray and status items are negative
}

/// The previews of the windows behind the button the pointer rests on (#2550), or Search's tip.
pub(super) unsafe fn preview(hwnd: HWND) {
    if HOT.get() == (hwnd, SEARCH) && !crate::mac_dock() && !fly::any_open() {
        return search::tip(hwnd);
    }
    let Some(h) = preview_target(hwnd, HOT.get()) else { return };
    if fly::any_open() {
        return;
    }
    let cx = at_monitor(hwnd, || if crate::mac_dock() { dock::button_cx(hwnd, h) } else { button_cx(hwnd, h) });
    if !cx.is_some_and(|cx| crate::thumbs::show_preview_on(hwnd, h, cx, wins_here(hwnd, h))) {
        crate::thumbs::hide_preview(); // another button's
    }
}
