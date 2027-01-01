use super::*;

pub(in super::super) fn size(k: Kind) -> (i32, i32) {
    match k {
        Kind::Quick if crate::mac() => (QW, sl_top() + 44 * sliders() + Q_OUT + 6 + 60 + 10 + 36 + QM),
        Kind::Quick => (360, sl_top() + 44 * sliders() + OUTPUT_H + 12 + (MEDIA_H - 8) + 12 + 48),
        Kind::Volume => draw::volume_size(),
        Kind::Cal if CAL_MINI.get() => (mz(CAL_W), mz(CAL_H)), // the month alone, from the island's date
        Kind::Cal => (CAL_W, cal_metrics().total_h),
        Kind::Wifi => (360, wifi_rows().2),
        Kind::Night => (360, 174),
        Kind::Bt => (360, bt_rows().2),
        Kind::Mixer => mixer::mixer_size(),
        Kind::Brightness => displays::panel_size(),
        Kind::Start => (start_w(), start_h()),
        Kind::Menu => (mw(), menu_rows().1),
        Kind::Tools => crate::fly::draw::tools_size(),
    }
}

pub(in super::super) fn tile_caps() -> TileCaps {
    TileCaps {
        wifi: crate::quick::has_wifi(),
        bluetooth: crate::quick::has_bluetooth(),
        airplane: crate::quick::has_airplane(),
        hotspot: crate::quick::has_hotspot(),
        // not on the glass panel: its row of round switches has room for five
        vpn: crate::quick::has_vpn() && !crate::mac(),
        rotation: crate::quick::rotation_supported(),
    }
}
