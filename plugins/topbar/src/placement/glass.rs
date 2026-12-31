use super::*;

/// The macOS style's frosted glass and hairline border on a bar or panel window, or neither in the other styles.
pub(crate) unsafe fn mac_glass(hwnd: HWND) {
    // the macOS style: a layered window with per-pixel alpha, its glass drawn by rust-glass (liquid.rs)
    if mac() {
        // square for Windows (DWMWCP_DONOTROUND): the corners are in the picture, and a window Windows rounds gets a
        // shadow and a clip of its own radius, which showed around the glass
        let square: i32 = 1;
        DwmSetWindowAttribute(hwnd, 33, &square as *const i32 as _, 4);
        liquid::adopt(hwnd);
        if liquid::enabled() {
            liquid::warm();
        } else {
            liquid::sync_gpu();
        }
    } else if !GetPropW(hwnd, wide("liquid").as_ptr()).is_null() {
        liquid::release(hwnd);
        settings::apply_opacity(hwnd);
    }
    if mac() {
        i18n::style::set_glass(hwnd, 0, None);
        let none = 0xFFFF_FFFEu32; // DWMWA_COLOR_NONE: the glass draws its own rim
        DwmSetWindowAttribute(hwnd, 34, &none as *const u32 as _, 4);
    } else {
        i18n::style::set_glass(hwnd, 0, None);
        let none = 0xFFFF_FFFFu32; // DWMWA_COLOR_DEFAULT
        DwmSetWindowAttribute(hwnd, 34, &none as *const u32 as _, 4);
    }
}
