use super::*;

pub(super) fn needs_arw_hide(arrange: i32) -> bool {
    (arrange & ARW_HIDE) == 0
}

/// Sets ARW_HIDE for this session (fWinIni = 0) when missing so minimized windows hide off-screen without Explorer.
pub(in super::super) fn ensure_hide_minimized() {
    unsafe {
        let mut mm: MINIMIZEDMETRICS = zeroed();
        mm.cbSize = size_of::<MINIMIZEDMETRICS>() as u32;
        if SystemParametersInfoW(SPI_GETMINIMIZEDMETRICS, mm.cbSize, &mut mm as *mut _ as *mut _, 0) != 0
            && needs_arw_hide(mm.iArrange)
        {
            mm.iArrange |= ARW_HIDE;
            SystemParametersInfoW(SPI_SETMINIMIZEDMETRICS, mm.cbSize, &mut mm as *mut _ as *mut _, 0);
        }
    }
}

pub(in super::super) fn is_window_metrics_change(wp: WPARAM, lp: LPARAM) -> bool {
    if wp == SPI_SETMINIMIZEDMETRICS as usize {
        return true;
    }
    if wp != 0 || lp == 0 {
        return false;
    }
    unsafe {
        let mut len = 0usize;
        let ptr = lp as *const u16;
        while len < 32 && *ptr.add(len) != 0 { len += 1; }
        String::from_utf16_lossy(std::slice::from_raw_parts(ptr, len)).eq_ignore_ascii_case("WindowMetrics")
    }
}
