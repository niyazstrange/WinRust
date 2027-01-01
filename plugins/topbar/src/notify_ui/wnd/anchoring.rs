use super::*;

pub(super) unsafe fn current_anchor() -> AnchorInput {
    let mon = barmon::rect();
    let mut work = mon;
    let bar_hwnd = BAR.load(Relaxed) as HWND;
    if !bar_hwnd.is_null() {
        let mut mi: MONITORINFO = zeroed();
        mi.cbSize = size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(MonitorFromWindow(bar_hwnd, MONITOR_DEFAULTTONEAREST), &mut mi) != 0 {
            work = [mi.rcWork.left, mi.rcWork.top, mi.rcWork.right, mi.rcWork.bottom];
        }
    }
    let mut br: RECT = zeroed();
    let bar_visible = !bar_hwnd.is_null() && IsWindowVisible(bar_hwnd) != 0 && GetWindowRect(bar_hwnd, &mut br) != 0;
    let edge = match i18n::style::side() {
        i18n::style::Side::Top => BarEdge::Top,
        i18n::style::Side::Left => BarEdge::Left,
        i18n::style::Side::Right => BarEdge::Right,
        i18n::style::Side::Bottom if at_top() => BarEdge::Top,
        i18n::style::Side::Bottom => BarEdge::Bottom,
    };
    let mode = mode_for(mac_dock(), dock(), opt(Opt::FitContent) != 0, opt(Opt::FloatDock) != 0);
    let scale = SCALE.get().max(0.5);
    let bh = (br.bottom - br.top).max(0);
    let square = style().square();
    let dock_r = if square { 0.0 } else if mac_dock() { mac::radius(bh) as f32 } else if i18n::win11() { (8.0 * scale).min(bh as f32 * 0.5) } else { bh as f32 * 0.5 };
    AnchorInput { mon, work, bar: [br.left, br.top, br.right, br.bottom], bar_visible, edge, mode, side: notify_side_from_opt(opt(Opt::NotifySide)), scale, square, dock_r }
}
