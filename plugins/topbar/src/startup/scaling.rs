use super::*;

pub(super) unsafe fn init_dpi_awareness() {
    let _ = winrust_common::dpi::per_monitor_aware_v2();
}

pub(crate) unsafe fn main_bar_scale() -> f32 {
    use windows_sys::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
    let (mut dx, mut dy) = (0u32, 0u32);
    let mon = barmon::hmon();
    if !mon.is_null() && GetDpiForMonitor(mon, MDT_EFFECTIVE_DPI, &mut dx, &mut dy) == 0 && dx > 0 {
        return dx as f32 / 96.0;
    }
    let dc = GetDC(null_mut());
    let s = GetDeviceCaps(dc, LOGPIXELSX as i32) as f32 / 96.0;
    ReleaseDC(null_mut(), dc);
    if s > 0.0 { s } else { 1.0 }
}

pub(crate) unsafe fn apply_main_scale(s: f32) -> bool {
    if !s.is_finite() || s <= 0.0 {
        return false;
    }
    let changed = (SCALE.get() - s).abs() >= 0.001;
    SCALE.set(s);
    SCALE_BITS.store(s.to_bits(), Relaxed);
    if changed {
        reload_icons();
    }
    changed
}
