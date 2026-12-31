use super::*;

/// Applies a full style transition (from a broadcast or a direct `style.txt` edit on disk).
pub(crate) unsafe fn apply_style_change(hwnd: HWND) {
    let cur = (style(), i18n::style::glass_cfg().liquid);
    LAST_STYLE.set(Some(cur));
    winrust_common::dwrite::invalidate_formats();
    icon_contrast::clear_cache();
    tray_grid::invalidate();
    cleanup_inactive_style();
    clear_clock_prefs();
    reload_icons();
    relook(true);
    crate::frame::sync(); // start the Caelestia frame as soon as the style changes
    second::invalidate();
    crate::paint::atmosphere::refresh_popups();
    island::update();
    notify_ui::on_theme_changed();
    if !hwnd.is_null() {
        InvalidateRect(hwnd, null(), 0);
    }
}

/// Detects direct edits to `style.txt` or `glass.txt` that arrived without `WinRustStyleChanged`.
pub(super) unsafe fn poll_style_change(hwnd: HWND) {
    let cur = (style(), i18n::style::glass_cfg().liquid);
    let tr = style_transition(LAST_STYLE.get(), cur);
    if LAST_STYLE.get().is_none() {
        LAST_STYLE.set(Some(cur));
        return;
    }
    if tr.style_changed {
        apply_style_change(hwnd);
    } else if tr.stop_liquid_gpu {
        LAST_STYLE.set(Some(cur));
        liquid::sync_gpu();
        InvalidateRect(hwnd, null(), 0);
        second::invalidate();
    } else {
        LAST_STYLE.set(Some(cur));
    }
}
