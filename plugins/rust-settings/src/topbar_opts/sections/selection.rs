use super::*;

pub(in super::super) fn choose(owner: HWND, id: u8, i: usize) {
    match id {
        0 => write_opt("topbar-island-notch.txt", i.min(1) as u32, 0),
        1 => {
            if let Some(d) = appdata_dir() {
                write_opt_in(&d, "topbar-island-rest.txt", i.min(2) as u32);
                write_opt_in(&d, "topbar-island-slim.txt", 0);
                write_opt_in(&d, "topbar-island-keep-open.txt", 0);
            }
            reload_topbar(0);
        }
        2 => if let Some(&v) = ISLAND_SIZES.get(i) { write_opt("topbar-island-alert-size.txt", v, 1); },
        3 => write_opt("topbar-island-speed.txt", i.min(2) as u32, 0),
        4 => write_opt("topbar-island-delay.txt", i.min(2) as u32, 0),
        5 => if let Some(&ms) = HIDE_DELAYS.get(i) { write_opt("topbar-hide-delay.txt", if ms == 2000 { 0 } else { ms }, 0); },
        6 => if let Some(&px) = APP_ICON_PX.get(i) { write_opt("topbar-navigation-icon-px.txt", px, 0); },
        7 => if let Some(&px) = TRAY_ICON_PX.get(i) { write_opt("topbar-tray-icon-px.txt", px, 0); },
        8 => if let Some(&px) = APP_ICON_PX.get(i) { write_opt("topbar-app-icon-px.txt", px, 0); },
        9 => if let Some(&v) = SPACINGS.get(i) { write_opt("topbar-spacing.txt", v, 0); },
        10 => write_opt("topbar-attention.txt", i.min(2) as u32, 0),
        11 => write_opt("topbar-indicator-style.txt", i.min(3) as u32, 0),
        12 => if let Some(&v) = TEXT_PCTS.get(i) { write_opt("topbar-font-percent.txt", if v == 100 { 0 } else { v }, 0); },
        13 => write_opt("topbar-widget-cpu.txt", i.min(2) as u32, 0),
        14 => write_opt("topbar-start-recent.txt", [0, 2, 1].get(i).copied().unwrap_or(0), 0),
        15 => write_opt("topbar-power-order.txt", i.min(5) as u32, 0),
        16 => write_opt("topbar-preview-delay.txt", [1, 0, 2].get(i).copied().unwrap_or(0), 0),
        17 => write_opt("topbar-group-click.txt", i.min(2) as u32, 0),
        18 => write_opt("topbar-mid-click.txt", i.min(2) as u32, 0),
        19 => write_opt("topbar-drag-cancel.txt", i.min(2) as u32, 0),
        20 => write_opt("topbar-shot-color-rgb.txt", i.min(1) as u32, 0),
        21 => write_opt("topbar-shot-hint.txt", [0, 2, 1].get(i).copied().unwrap_or(0), 0),
        22 => write_opt("topbar-shot-format.txt", i.min(2) as u32, 0),
        23 => if let Some(&q) = JPG_QUALS.get(i) { write_opt("topbar-shot-quality.txt", q, 0); },
        24 => { let f = clock_format(); set_clock_format(ClockFormat { hour: [0, 12, 24].get(i).copied().unwrap_or(0), ..f }); }
        25 => { let f = clock_format(); set_clock_format(ClockFormat { date: i.min(3) as u8, ..f }); }
        29 => write_opt(super::super::HIDE_SLIDE_FILE, if i <= 2 { i as u32 } else { 0 }, 0),
        30 => if i == 3 { super::super::start_icon::pick_and_apply(owner); } else { write_opt("topbar-start-icon.txt", match i { 1 => 1, 2 => 2, _ => 0 }, 0); },
        32 => write_opt("topbar-notify-side.txt", i.min(1) as u32, 0),
        34 => write_opt(NO_TOASTS_FILE, toast_mode_value(i), 0),
        35 => write_opt("topbar-never-combine.txt", i.min(2) as u32, 0),
        _ => { super::super::editors::extra_choose(id, i); }
    }
}
