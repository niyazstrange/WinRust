use super::*;

pub(crate) fn power_rows() -> Vec<Row> {
    let head = |s: &str| Row::Header(s.into());
    let snap = power_cache::power_snapshot();
    let mode_op = if snap.as_ref().is_some_and(|s| s.mode_choosable) { Op::PowerMode } else { Op::Nop };
    let saver_rows = snap
        .as_ref()
        .and_then(|s| s.saver_at)
        .map_or_else(Vec::new, |_| vec![
            Row::Cycle(tr!("rust_settings.turn_energy_saver_on_at_battery_level").into(), power_cache::saver_text, Op::SaverAt),
        ]);
    let lid_rows = snap
        .as_ref()
        .and_then(|s| s.lid_actions)
        .map_or_else(Vec::new, |actions| vec![
            Row::Cycle(tr!("rust_settings.lid_close_action_on_battery").into(), power_cache::lid_battery_text, Op::Lid { battery: true, actions }),
            Row::Cycle(tr!("rust_settings.lid_close_action_plugged_in").into(), power_cache::lid_ac_text, Op::Lid { battery: false, actions }),
        ]);
    let drive_rows = power_cache::drives_snapshot()
        .unwrap_or_default()
        .into_iter()
        .map(|(l, free, total, disk_label)| {
            // "Drive C: · Samsung SSD 990 PRO 2TB · SSD": the disk's model and type when Windows reports them
            let drive = drive_name(l);
            let label = match disk_label {
                Some(d) => format!("{drive} · {d}"),
                None => drive,
            };
            Row::Info(label, trf!("rust_settings.free_of", power::size(free), power::size(total)))
        })
        .collect();
    [
        vec![
            head(tr!("rust_settings.power")),
            Row::Cycle(tr!("rust_settings.battery").into(), power_cache::battery_text, Op::Nop),
            hinted(Row::Cycle(tr!("rust_settings.power_plan").into(), power_cache::plan_text, Op::Plan), tr!("rust_settings.classic_windows_profile_controlling_slee")),
            hinted(Row::Cycle(tr!("rust_settings.power_mode").into(), power_cache::mode_text, mode_op), tr!("rust_settings.balances_performance_and_battery_life_on")),
            Row::Cycle(tr!("rust_settings.turn_screen_off_after").into(), power_cache::screen_text, Op::Screen),
            Row::Cycle(tr!("rust_settings.sleep_after").into(), power_cache::sleep_text, Op::Sleep),
        ],
        saver_rows,
        lid_rows,
        vec![
            head(tr!("rust_settings.storage")),
            hinted(toggle_row(tr!("rust_settings.storage_sense_auto_cleanup"), STORAGE_SENSE, "01", 1, 0), tr!("rust_settings.automatically_deletes_temporary_files_an")),
        ],
        drive_rows,
        vec![
            head(tr!("rust_settings.disk_cleanup")),
            Row::Item(tr!("rust_settings.temporary_files_older_than_a_day").into(), ext::temp_text(), Cmd::CleanTemp),
            Row::Item(tr!("rust_settings.recycle_bin_2").into(), ext::bin_text(), Cmd::EmptyBin),
        ],
    ]
    .into_iter()
    .flatten()
    .collect()
}
