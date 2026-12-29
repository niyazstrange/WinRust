use super::*;

/// A window with no frame left at all, neither a title nor a sizing border. Maximized and as big as the monitor it is
/// an app in full screen: Chromium browsers and some players stay "maximized" when their video takes the screen,
/// and they take off both. An app that is frameless by design keeps the sizing border while it is merely maximized.
pub(crate) fn bare(style: u32) -> bool {
    style & WS_CAPTION != WS_CAPTION && style & WS_THICKFRAME == 0
}

/// Does `w` cover whole the monitor it is on (a fullscreen game, video or viewer)?
/// Fails closed (returns true) if monitor info cannot be queried during a display mode switch.
pub(crate) unsafe fn covers_own_monitor(w: HWND) -> bool {
    let mut mi: MONITORINFO = zeroed();
    mi.cbSize = size_of::<MONITORINFO>() as u32;
    if GetMonitorInfoW(MonitorFromWindow(w, MONITOR_DEFAULTTONEAREST), &mut mi) == 0 { return true; }
    window_covers_monitor(w, mi.rcMonitor, GetWindowLongW(w, GWL_STYLE) as u32, IsZoomed(w) != 0)
}

/// Every monitor, in the caller's DPI context, like the one-monitor queries above; the `fallback` monitor if the
/// enumeration gives none (a display mode switch in flight), so detection never loses the monitor it had.
pub(super) unsafe fn all_monitors(fallback: HMONITOR) -> Vec<RECT> {
    let mut v: Vec<RECT> = crate::barmon::all().into_iter().map(|(_, m, _)| second::rect(m)).collect();
    if v.is_empty() {
        let mut mi: MONITORINFO = zeroed();
        mi.cbSize = size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(fallback, &mut mi) != 0 {
            v.push(mi.rcMonitor);
        }
    }
    v
}

/// Every monitor `w` covers whole, by its own rect and style: the per-monitor form of `window_covers_monitor`.
pub(super) unsafe fn window_covered_monitors(w: HWND, monitors: &[RECT]) -> Vec<RECT> {
    let style = GetWindowLongW(w, GWL_STYLE) as u32;
    let zoomed = IsZoomed(w) != 0;
    if zoomed && !bare(style) {
        return Vec::new();
    }
    let mut outer: RECT = zeroed();
    if GetWindowRect(w, &mut outer) == 0 {
        return Vec::new();
    }
    let mut client: RECT = zeroed();
    let mut origin = POINT { x: 0, y: 0 };
    let client = if GetClientRect(w, &mut client) == 0 || ClientToScreen(w, &mut origin) == 0 {
        None
    } else {
        Some(RECT { left: origin.x, top: origin.y, right: origin.x + client.right, bottom: origin.y + client.bottom })
    };
    covered_monitors(outer, style & WS_CAPTION == WS_CAPTION, zoomed, client, monitors)
}

unsafe fn window_covers_monitor(w: HWND, monitor: RECT, style: u32, zoomed: bool) -> bool {
    if zoomed && !bare(style) {
        return false;
    }
    let mut outer: RECT = zeroed();
    if GetWindowRect(w, &mut outer) == 0 {
        return false;
    }
    covers_monitor(outer, monitor, style & WS_CAPTION == WS_CAPTION, zoomed, || {
        let mut client: RECT = zeroed();
        let mut origin = POINT { x: 0, y: 0 };
        if GetClientRect(w, &mut client) == 0 || ClientToScreen(w, &mut origin) == 0 {
            return None;
        }
        Some(RECT { left: origin.x, top: origin.y, right: origin.x + client.right, bottom: origin.y + client.bottom })
    })
}

/// A framed maximized window overhangs the monitor (#88), and a non-zoomed framed window filling `rcWork == rcMonitor`
/// under auto-hide has Win10 DWM side borders (`-7`/`-8`) with its title bar still on screen. A windowed game that
/// pushed its title bar above the screen overhangs the top more than the sides (`top_over > left_over`) and its client
/// area itself covers the monitor.
pub(crate) fn covers_monitor(outer: RECT, monitor: RECT, caption: bool, zoomed: bool, client: impl FnOnce() -> Option<RECT>) -> bool {
    let covers = |r: RECT| r.left <= monitor.left && r.top <= monitor.top && r.right >= monitor.right && r.bottom >= monitor.bottom;
    if !covers(outer) || (caption && zoomed) {
        return false;
    }
    if caption {
        let left_over = (monitor.left - outer.left).max(0);
        let top_over = (monitor.top - outer.top).max(0);
        if left_over > 1 || top_over > 1 {
            return top_over > left_over && client().is_some_and(covers);
        }
        return client().is_none_or(covers);
    }
    true
}
