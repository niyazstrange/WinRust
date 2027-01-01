use super::*;

/// Runs `f` in PER_MONITOR_AWARE_V2 at the main bar monitor's live DPI, passing its real physical rect and `barmon::rect()`.
pub(in super::super) unsafe fn at_main_bar<R>(f: impl FnOnce([i32; 4], [i32; 4]) -> R) -> R {
    use windows_sys::Win32::Graphics::Gdi::{MONITOR_DEFAULTTOPRIMARY, MonitorFromPoint};
    use windows_sys::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI, SetThreadDpiAwarenessContext};
    let sys_mon = crate::barmon::rect();
    let bar_hw = crate::BAR.load(Relaxed) as HWND;
    let ctx = SetThreadDpiAwarenessContext(-4isize as _); // PER_MONITOR_AWARE_V2
    // not MonitorFromWindow(bar): an auto-hidden bar waits past its monitor's edge, which may be on another monitor
    let hmon = if !bar_hw.is_null() && IsWindow(bar_hw) != 0 {
        crate::barmon::hmon()
    } else {
        MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY)
    };
    let mut mi: MONITORINFO = zeroed();
    mi.cbSize = size_of::<MONITORINFO>() as u32;
    let mon = if !hmon.is_null() && GetMonitorInfoW(hmon, &mut mi) != 0 {
        [mi.rcMonitor.left, mi.rcMonitor.top, mi.rcMonitor.right, mi.rcMonitor.bottom]
    } else {
        sys_mon
    };
    let (mut dx, mut dy) = (0u32, 0u32);
    let live_scale = if !hmon.is_null() && GetDpiForMonitor(hmon, MDT_EFFECTIVE_DPI, &mut dx, &mut dy) == 0 && dx > 0 {
        dx as f32 / 96.0
    } else {
        SCALE.get()
    };
    let prev_scale = SCALE.replace(live_scale);
    let out = f(mon, sys_mon);
    SCALE.set(prev_scale);
    SetThreadDpiAwarenessContext(ctx);
    out
}

/// Runs `f` with the rectangle of `bar` in real pixels (what the panel's window uses) and at its monitor's scale.
pub(in super::super) unsafe fn at_bar(bar: HWND, f: impl FnOnce(RECT)) {
    use windows_sys::Win32::UI::HiDpi::{GetDpiForWindow, SetThreadDpiAwarenessContext};
    let ctx = SetThreadDpiAwarenessContext(-4isize as _); // PER_MONITOR_AWARE_V2
    let mut b: RECT = zeroed();
    GetWindowRect(bar, &mut b);
    let dpi = GetDpiForWindow(bar);
    let scale = SCALE.replace(if dpi == 0 { SCALE.get() } else { dpi as f32 / 96.0 });
    f(b);
    SCALE.set(scale);
    SetThreadDpiAwarenessContext(ctx);
}

/// The left edge of the panel `k`, `w` wide, over another monitor's bar from `left` to `right`. The Oxid dock and a bar with
/// its buttons at the left begin with Start (`start_left`): its panel opens over the button, not in the middle.
#[cfg(test)]
pub(in super::super) fn over_bar_x(k: Kind, (left, right): (i32, i32), w: i32, start_left: bool, margin: i32) -> i32 {
    match k {
        Kind::Start if start_left => left,
        Kind::Start => (left + right - w) / 2,
        _ => right - w - margin,
    }
}

pub(in super::super) unsafe fn place_at_bar(k: Kind, bar_hwnd: HWND, bar: RECT, top: bool) {
    let mut mi: MONITORINFO = zeroed();
    mi.cbSize = size_of::<MONITORINFO>() as u32;
    let mon = (GetMonitorInfoW(MonitorFromRect(&bar, MONITOR_DEFAULTTONEAREST), &mut mi) != 0)
        .then_some([mi.rcMonitor.left, mi.rcMonitor.top, mi.rcMonitor.right, mi.rcMonitor.bottom]);
    let edge = crate::second::edge_of(bar_hwnd);
    let br = [bar.left, bar.top, bar.right, bar.bottom];
    // Start's height comes from the room on this monitor, not on the main one (a taller monitor showed fewer rows)
    BAR_ROOM.set(mon.map_or(0, |m| crate::second::panel_room(m, br, sc(16), edge)));
    let (w, h) = (sc(size(k).0), sc(size(k).1));
    // not `opens_at_left`: these bars keep Start with the other buttons when the main one has it alone in the corner
    let start_left = crate::mac_dock() || i18n::style::align_left();
    let start_y = if k == Kind::Start && edge.is_vert() { crate::second::start_y(bar_hwnd) } else { None };
    let (x, y) = crate::second::panel_pos(k == Kind::Start, mon, br, w, h, start_left, start_y, sc(8), edge);
    FIN.set((x, y));
    FIN_TOP.set(top);
    settle(k, x, y, w, h);
}
