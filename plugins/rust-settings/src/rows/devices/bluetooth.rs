use super::*;

/// What a row says while something runs for its device.
pub(in super::super) fn doing_text(what: bt::Doing) -> &'static str {
    match what {
        bt::Doing::Pairing => tr!("rust_settings.pairing"),
        bt::Doing::Connecting => tr!("rust_settings.connecting_2"),
        bt::Doing::Disconnecting => tr!("rust_settings.disconnecting"),
        bt::Doing::Removing => tr!("rust_settings.removing"),
    }
}

pub(crate) fn bt_rows() -> Vec<Row> {
    let s = bt::state();
    let head = |x: &str| Row::Header(x.into());
    let label = if s.bt.is_some() { "Bluetooth".into() } else { tr!("rust_settings.bluetooth_no_adapter").into() };
    let radio = Row::Switch(label, bt_on, Op::Bt);
    if s.search != bt::Search::Folded { return super::bt_picker::rows(&s, radio); }
    let mut rows = vec![head("Bluetooth"), radio, Row::Switch(tr!("rust_settings.airplane_mode").into(), air_on, Op::Air)];
    if s.bt.is_some() { rows.push(super::bt_picker::find_row()); }
    if s.bt == Some(true) {
        rows.push(head(tr!("rust_settings.paired_devices")));
        if s.paired.is_empty() {
            let title = tr!("rust_settings.no_paired_devices_yet");
            rows.push(Row::State(title.into(), String::new(), Tone::Off));
        }
        for d in &s.paired {
            let st = if let Some(what) = s.doing(&d.id) { doing_text(what) } else if d.connected { tr!("rust_settings.connected") } else { tr!("rust_settings.paired") };
            rows.push(Row::Item(d.name.clone(), st.into(), Cmd::BtDevice(d.id.clone())));
        }
        // Explorer's tray icon for this is gone without Explorer (#341)
        rows.push(head(tr!("rust_settings.file_transfer")));
        rows.push(Row::Item(tr!("rust_settings.send_files").into(), String::new(), Cmd::BtFiles("-send")));
        rows.push(Row::Item(tr!("rust_settings.receive_files").into(), String::new(), Cmd::BtFiles("-receive")));
    }
    rows
}
