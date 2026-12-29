use super::*;

/// Every monitor but the one that hosts the main bar.
pub unsafe fn others() -> Vec<[i32; 4]> {
    monitors().into_iter().map(|(m, ..)| m).collect()
}

/// The monitors that show one of Explorer's own taskbars (visible): their work area is Explorer's to reserve.
pub(super) unsafe fn taskbar_monitors() -> Vec<[i32; 4]> {
    tray().into_iter().filter(|&t| !t.is_null() && IsWindowVisible(t) != 0).filter_map(|t| {
        let mut mi: MONITORINFO = zeroed();
        mi.cbSize = size_of::<MONITORINFO>() as u32;
        (GetMonitorInfoW(MonitorFromWindow(t, MONITOR_DEFAULTTONEAREST), &mut mi) != 0).then_some([mi.rcMonitor.left, mi.rcMonitor.top, mi.rcMonitor.right, mi.rcMonitor.bottom])
    }).collect()
}

/// Monitors other than the bar's own that get no WinRust bar and no visible Explorer taskbar, with their current work
/// area. Their work area must be the whole monitor: a stale smaller area would shrink their maximized windows.
pub(super) unsafe fn free_work_areas(barred: &[[i32; 4]]) -> Vec<([i32; 4], [i32; 4])> {
    let taskbars = taskbar_monitors();
    monitors().into_iter().map(|(m, w, _)| (m, w)).filter(|(m, _)| workarea::free_monitor(*m, barred, &taskbars)).collect()
}

/// The other monitors that get a bar: all but the displays without a taskbar. (monitor rect, current work area)
pub(super) unsafe fn with_bar() -> Vec<([i32; 4], [i32; 4])> {
    let list = hidden();
    monitors().into_iter().filter(|(.., dev)| !hidden_display(&list, dev)).map(|(m, w, _)| (m, w)).collect()
}
