use super::*;

pub(in super::super) fn flag_state(id: u8) -> Option<bool> {
    let on = match id {
        0 => read_opt("topbar-island.txt") != 0,
        1 => island_hud_on(),
        18 => winrust_common::startmenu::load().layout == winrust_common::startmenu::StartLayout::Grid,
        47 => read_opt("topbar-prtsc-region.txt") == 1,
        49 => read_opt("topbar-shot-no-clipboard.txt") == 0,
        50 => read_opt("topbar-shot-no-file.txt") == 0,
        53 => clock_format().seconds,
        54 => clock_format().weekday,
        55 => clock_format().week,
        56 => clock_format().date_first,
        57 => clock_format().inline,
        70..=77 => return enhancements::flag(id),
        60..=69 => return editors::extra_flag_state(id),
        START_POWER_FLAG_BASE..=96 => appdata_dir().is_none_or(|d| start_power_shown_in(&d, id - START_POWER_FLAG_BASE)),
        _ => {
            let &(_, file, inv) = FLAGS.iter().find(|f| f.0 == id as usize)?;
            let v = read_opt(file);
            if inv { v == 0 } else { v != 0 }
        }
    };
    Some(on)
}

pub(crate) fn toggle_flag(id: u8) {
    match id {
        tiler::FLAG => tiler::toggle(),
        // topbar-island-quiet.txt stays as it is: 0 follows this switch, so an island switched off is silent too (#3417)
        0 => write_opt("topbar-island.txt", (read_opt("topbar-island.txt") == 0) as u32, 0),
        1 => write_opt("topbar-island-quiet.txt", if island_hud_on() { 1 } else { 2 }, 0),
        18 => { let mut p = winrust_common::startmenu::load(); p.toggle_list(); if winrust_common::startmenu::save(p) { winrust_common::startmenu::broadcast(); } }
        47 => write_opt("topbar-prtsc-region.txt", if read_opt("topbar-prtsc-region.txt") == 1 { 2 } else { 1 }, 0),
        49 => {
            let next = (read_opt("topbar-shot-no-clipboard.txt") == 0) as u32;
            write_opt("topbar-shot-no-clipboard.txt", next, 0);
            if next != 0 { write_opt("topbar-shot-no-file.txt", 0, 0); }
        }
        50 => {
            let next = (read_opt("topbar-shot-no-file.txt") == 0) as u32;
            write_opt("topbar-shot-no-file.txt", next, 0);
            if next != 0 { write_opt("topbar-shot-no-clipboard.txt", 0, 0); }
        }
        53..=57 => {
            let mut f = clock_format();
            match id {
                53 => f.seconds = !f.seconds,
                54 => f.weekday = !f.weekday,
                55 => f.week = !f.week,
                56 => f.date_first = !f.date_first,
                _ => f.inline = !f.inline,
            }
            set_clock_format(f);
        }
        70..=77 => enhancements::toggle(id),
        60..=69 => editors::extra_toggle_flag(id),
        START_POWER_FLAG_BASE..=96 => {
            if let Some(d) = appdata_dir() {
                toggle_start_power_in(&d, id - START_POWER_FLAG_BASE);
            }
            reload_topbar(0);
        }
        _ => {
            let Some(&(_, file, _)) = FLAGS.iter().find(|f| f.0 == id as usize) else { return };
            write_opt(file, (read_opt(file) == 0) as u32, 0);
        }
    }
}
