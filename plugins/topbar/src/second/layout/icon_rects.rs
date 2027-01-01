use super::*;

pub(crate) unsafe fn tray_icon_rects(index: usize) -> Vec<(HWND, RECT)> {
    bars().into_iter().filter_map(|(window, _)| {
        if IsWindowVisible(window) == 0 { return None; }
        if floats(window) { return dock::tray_rect(window, index).map(|r| (window, r)); }
        at_monitor(window, || {
            let (side, shown) = right(window); // a hidden tray shows no icon: no rectangle to light up or click
            let slot = shown.iter().position(|&i| i == index)?;
            let mut client = RECT::default();
            let size = sc(crate::tray::tray_px());
            let is_v = edge_of(window).is_vert();
            (GetClientRect(window, &mut client) != 0)
                .then_some((window, if is_v { vertical::tray_icon_bounds(client, &side, slot, size) } else { tray_icon_bounds(client, &side, slot, size) }))
        })
    }).collect()
}
