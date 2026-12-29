use super::*;

pub(crate) fn attention_mode() -> attention::Mode {
    if quiet::on() { attention::Mode::Off } else { attention::Mode::from_opt(opt(Opt::Attention)) }
}

pub(crate) fn flash_phase() -> bool { attention_mode().lit(FLASH_ON.get()) }

/// Keep the bar up through both phases of a blink, only where the flashing button is shown.
pub(crate) fn attention_on_bar(mon: isize) -> bool {
    FLASH.with_borrow(|f| !f.is_empty()) && attention_mode() != attention::Mode::Off
        && BTNS.with_borrow(|buttons| buttons.iter().any(|b| b.mon == mon && !b.wins.is_empty() && flashing_in(&b.wins)))
}

pub(crate) fn blink_pending() -> bool {
    attention_mode().needs_timer(FLASH.with_borrow(|f| !f.is_empty()))
}

pub(crate) unsafe fn redraw_attention(hwnd: HWND) {
    InvalidateRect(hwnd, null(), 0);
    second::invalidate();
    let fly = TRAYFLY.get();
    if !fly.is_null() { InvalidateRect(fly, null(), 0); }
    let pv = thumbs::PVWND.get();
    if !pv.is_null() && IsWindowVisible(pv) != 0 { InvalidateRect(pv, null(), 0); }
}

pub(crate) unsafe fn sync_attention(hwnd: HWND) {
    FLASH_ON.set(true);
    if blink_pending() {
        SetTimer(hwnd, FLASH_TIMER, 500, None);
    } else {
        KillTimer(hwnd, FLASH_TIMER);
    }
    redraw_attention(hwnd);
}
