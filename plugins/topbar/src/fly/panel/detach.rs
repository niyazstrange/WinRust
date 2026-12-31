use super::*;

pub(super) fn detach_active() -> HWND {
    unsafe { unfocused_unwatch() };
    let h = FH.replace(null_mut());
    reset_start_wheel();
    unsafe { close_start_letters(); close_pin_group(h, true); cancel_pin_drag(true); }
    draw::release_canvas();
    match FLY.replace(None) {
        Some(Kind::Night) => winrust_common::night_light::end_drag(),
        Some(k @ (Kind::Start | Kind::Menu)) => { if k == Kind::Menu { MPICK.take(); MBACK.take(); } flyout_changed(); } // release a pin's shell context menu even on dismissal
        Some(Kind::Mixer) => unsafe { mixer::on_close(); },
        Some(Kind::Brightness) => unsafe { displays::on_close(); },
        _ => {}
    }
    START_HW.store(0, Release);
    FLY_HW.store(0, Release);
    READ_TARGET.store(0, Relaxed);
    RECLAIM_TRIES.set(0);
    h
}

/// Detaches the current flyout for seamless replacement without destroying it yet, keeping foreground ownership on this thread.
pub(in super::super) fn detach_for_replace() -> HWND {
    let h = detach_active();
    MPICK.take(); MCLOSE.take(); MHEAD_ACT.take();
    unsafe {
        kill_ghost();
        if h.is_null() || IsWindow(h) == 0 { return null_mut(); }
        let bar_held = start_bar::forget();
        if (DRAG.replace(0) != 0 || bar_held) && GetCapture() == h { ReleaseCapture(); }
        KillTimer(h, 1); KillTimer(h, 2); KillTimer(h, 3); KillTimer(h, WIFI_RESIZE_TIMER);
        crate::liquid::aside(h, true);
        REPLACING.set(h);
        h
    }
}
