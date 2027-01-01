use super::*;

pub(super) unsafe fn refresh(h: HWND, m: u32, wp: WPARAM) -> bool {
    // Explorer can run without topbar. Desktop labels have a separate Windows font.
    let style_changed = m == winrust_common::style::msg()
        || (m == WM_SETTINGCHANGE && (wp == SPI_SETNONCLIENTMETRICS as usize || (desk() && wp == SPI_SETICONTITLELOGFONT as usize)));
    let windows_changed = matches!(m, WM_THEMECHANGED | WM_DWMCOLORIZATIONCOLORCHANGED | WM_SETTINGCHANGE)
        && (winrust_common::style::refresh_windows_look() | winrust_common::style::desktop::refresh());
    let text_changed = !desk() && m == WM_SETTINGCHANGE && text_size::reload();
    if style_changed || windows_changed || text_changed {
        // the topbar switched the WinRust style or UI font: take it now (the desktop's list keeps its see-through colours)
        if style_changed { winrust_common::style::reload(); ownstyle::load(); }
        menu::invalidate();
        if desk() {
            ui::dark_mode();
            desk_alpha::clear_label_cache(); fences::refresh_look(h);
            let list = ST.with_borrow(|st| st.list);
            if !list.is_null() {
                if style_changed {
                    set_desktop_spacing(list);
                    place_desk_list(list);
                }
            }
            if windows_changed { follow_wallpaper(h); }
            redraw_desktop(h);
        } else {
            rowicons::refresh_types();
            thumbicons::clear_cache(); listing::pictures::clear_caches();
            ui::restyle(h);
            winrust_common::icons::apply_explorer(h);
        }
        return true;
    }
    false
}
