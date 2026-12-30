use super::*;

pub(super) unsafe fn reload(hwnd: HWND) {
    unsafe {
        winrust_common::style::reload(); // the style or UI font changed: repaint in it
        glass::reload_aurora();
        frame(hwnd);
        winrust_common::icons::apply(hwnd, 1);
        if look::colors::sync() | look::caelestia::sync() {
            clamp_scroll(hwnd, 0);
            fx::FX.with_borrow_mut(|f| f.jump());
        }
        sync_ui_font_row(hwnd);
    }
}
