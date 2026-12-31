use super::*;

pub(in super::super) unsafe fn alt_tab(back: bool, by_row: bool) {
    let sw = SWWND.get();
    if IsWindowVisible(sw) == 0 {
        if by_row { return; } // A queued arrow must not reopen a dismissed switcher.
        let mut v = alt_tab_windows(); // z-order: the active window first, then the one before it
        let fg = GetForegroundWindow(); // keep the actual popup for cancellation and cursor restoration
        let front = recent::card_for(fg, &v).unwrap_or(fg);
        // per monitor: only the windows on the active window's monitor (the pointer's when the active window is not listed,
        // e.g. the desktop or the bar), shown on that monitor; one window or none too, never another monitor's. A minimized
        // window counts on the monitor of its restore rectangle (MonitorFromWindow uses it), where it comes back.
        let [ml, mt, mr, mb] = crate::barmon::rect();
        let mut mon = RECT { left: ml, top: mt, right: mr, bottom: mb };
        let known = |m: HMONITOR| Some(m).filter(|m| !m.is_null());
        let pointer = || {
            let mut p: POINT = zeroed();
            if GetCursorPos(&mut p) != 0 { known(MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST)) } else { known(crate::barmon::hmon()) }
        };
        let of = |w: HWND| known(MonitorFromWindow(w, MONITOR_DEFAULTTONEAREST));
        // the user can pick the pointer's monitor instead, wherever the active window is
        let active = (opt(Opt::AltTabPointer) == 0).then_some(front);
        let target = per_monitor(&mut v, active, of, pointer, i18n::style::alttab_per_monitor());
        if let Some(m) = target {
            let mut mi: MONITORINFO = zeroed();
            mi.cbSize = size_of::<MONITORINFO>() as u32;
            if GetMonitorInfoW(m, &mut mi) != 0 {
                mon = mi.rcMonitor;
            } else {
                v.clear(); // no rectangle to show it on: nothing, rather than another monitor's windows on the bar's one
            }
        }
        let n = v.len();
        if n == 0 {
            if GetAsyncKeyState(VK_MENU as i32) < 0 {
                keys(&[0xE8]); // the hook ate the Tab: a lone Alt release would open the active app's menu bar
            }
            return SWITCHING.store(false, Relaxed);
        }
        // Filtering preserves z-order within each tier. Only query topmost styles for
        // windows that made the grid, then move overlays behind normal windows (#549).
        v = recent::live_order(&v, front);
        let desktop = recent::apply_desktop(&mut v, front);
        SW.set((v, if back { n - 1 } else { usize::from(n > 1 && !desktop) }));
        SW_MON.set(mon);
        // a game in mouse-look clips the pointer to a pixel at its center and re-clips it while it keeps the focus, so the
        // pointer snaps back the moment it leaves the cards. Take the focus (as the system switcher does) so the game lets
        // the pointer go anywhere, and release the clip too in case it keeps it without the focus.
        let mut c: RECT = zeroed();
        ORIGIN.set(fg);
        SW_CLIP.set(None);
        if GetClipCursor(&mut c) != 0 && clipped(&c) {
            SW_CLIP.set(Some((c, fg)));
            ClipCursor(null());
            SetTimer(sw, SW_CLIP_TIMER, 10, None);
        }
        sw_layout(sw);
        outside_click::watch();
        // Own the foreground until the handoff, even when the cursor was not clipped.
        SW_ACTIVATING.set(true);
        force_fg(sw);
        SW_ACTIVATING.set(false);
        InvalidateRect(sw, null(), 0);
    } else {
        navigation::step(sw, back, by_row);
    }
}

pub(in super::super) unsafe fn alt_done(cancel: bool) {
    let sw = SWWND.get();
    KillTimer(sw, SW_CLIP_TIMER);
    switcher_hover::reset(sw, None);
    outside_click::unwatch();
    let previous = ORIGIN.take();
    let selected = SW.with_borrow(|(v, i)| v.get(*i).copied()).filter(|&w| IsWindowVisible(w) != 0);
    let target = if cancel || selected.is_none() {
        (GetForegroundWindow() == sw && IsWindowVisible(previous) != 0).then_some(previous)
    } else { selected };
    // Hiding the active popup first gives Windows a chance to reactivate the old app.
    handoff(target, |w| {
        if !cancel { recent::remember(previous, w); }
        if !cancel && w as isize != FS_WND.get() { FS_LEFT.set(now_ms()); }
        switch_to_card(w);
    }, || { ShowWindow(sw, SW_HIDE); });
    preview_material::release(sw);
    SW_HOVER.set(None);
    SW_ON_X.set(false);
    SW_CLOSE_PRESS.set(None);
    load::stop();
    SW_CARDS.with_borrow_mut(|(r, ids)| {
        thumbs::unregister(sw, ids);
        r.clear();
    });
    SW.take();
    if let Some((c, fg)) = SW_CLIP.take() {
        if GetForegroundWindow() == fg { ClipCursor(&c); }
    }
    update_remote_fg(GetForegroundWindow());
}
