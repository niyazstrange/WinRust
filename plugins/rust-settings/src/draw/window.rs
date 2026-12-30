use super::*;

pub(super) fn window_alpha(themed: bool, transparency: u8) -> u8 {
    if !themed { return 255; }
    let percent = transparency.min(winrust_common::style::atmos::MAX_TRANSPARENCY);
    (255 * (100 - u32::from(percent)) / 100) as u8
}

/// Dark or light borders, the border's colour and round corners (Windows 11; older Windows ignores the calls).
pub(crate) fn frame_color(t:&Theme) -> u32 {
    mix(t.bg,t.fg,if t.light {0.2} else {0.32})
}

pub(crate) unsafe fn frame(hwnd: HWND) {
    use windows_sys::Win32::Graphics::Dwm::*;
    let t = theme();
    let compact = mini::active();
    let set = |attr: i32, v: u32| unsafe { DwmSetWindowAttribute(hwnd,attr as u32,&v as *const u32 as _,4) };
    set(DWMWA_USE_IMMERSIVE_DARK_MODE,!t.light as u32);
    // DWM draws its own smaller corners outside our shaped popup. Only the
    // normal window should have a non-client border and compositor rounding.
    set(DWMWA_BORDER_COLOR,if compact { DWMWA_COLOR_NONE } else { if t.themed { t.sep } else { frame_color(&t) } });
    let corner = if compact || t.square { DWMWCP_DONOTROUND } else { DWMWCP_ROUND };
    set(DWMWA_WINDOW_CORNER_PREFERENCE,corner as u32);
    // The Settings window starts opaque. Remove layering again when the preset is disabled.
    let alpha = window_alpha(t.themed && frost::system().transparent, winrust_common::style::atmos::config().transparency);
    unsafe {
        let ex = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
        let opaque = ex & !WS_EX_LAYERED;
        let next = if alpha < 255 { opaque | WS_EX_LAYERED } else { opaque };
        if ex != next { SetWindowLongW(hwnd, GWL_EXSTYLE, next as i32); }
        if alpha < 255 && SetLayeredWindowAttributes(hwnd, 0, alpha, LWA_ALPHA) == 0 {
            SetWindowLongW(hwnd, GWL_EXSTYLE, opaque as i32);
        }
        frost::frame(hwnd, !t.light, !compact && automatic());
    }
}
