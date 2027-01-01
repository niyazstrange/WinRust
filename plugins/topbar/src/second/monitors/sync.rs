use super::*;

/// Creates, moves or removes the bars to match the monitors and settings. Called whenever the main bar is placed.
pub(crate) unsafe fn sync() {
    per_monitor(|| {
        APPLIED.set(Some(hidden()));
        own::forget_keys();
        let edge = current_edge();
        let main_mon = crate::barmon::rect();
        let want: Vec<[i32; 4]> = if enabled() { with_bar().into_iter().map(|(m, _)| m).collect() } else { Vec::new() };
        let want_extra = crate::panels::active(edge);
        let cur_second: Vec<[i32; 4]> = bars().into_iter().filter(|(w, _)| !is_extra(*w)).map(|b| b.1).collect();
        let cur_extra: Vec<([i32; 4], workarea::Edge)> = bars().into_iter().filter_map(|(w, m)| extra_of(w).map(|p| (m, p.edge))).collect();
        let want_extra_keys: Vec<([i32; 4], workarea::Edge)> = want_extra.iter().map(|p| (main_mon, p.edge)).collect();
        if cur_second != want || cur_extra != want_extra_keys {
            release();
            let hi = GetModuleHandleW(null());
            let class = wide("topbar_second");
            RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(proc), hInstance: hi, hCursor: LoadCursorW(null_mut(), IDC_ARROW), lpszClassName: class.as_ptr(), ..zeroed() });
            // made in this per-monitor aware context: at the monitor's real top left, placed in real pixels below
            let mut made: Vec<(HWND, [i32; 4])> = want.iter().filter_map(|&m| {
                let at = real_bar(m);
                let w = CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_LAYERED, class.as_ptr(), null(), WS_POPUP, at[0], at[1], 1, 1, null_mut(), null_mut(), hi, null());
                (!w.is_null()).then_some((w, m))
            }).collect();
            let mut extra_map = HashMap::new();
            for &p in &want_extra {
                let at = real_bar_extra(main_mon, p, edge, &want_extra);
                let w = CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_LAYERED, class.as_ptr(), null(), WS_POPUP, at[0], at[1], 1, 1, null_mut(), null_mut(), hi, null());
                if !w.is_null() {
                    made.push((w, main_mon));
                    extra_map.insert(w, p);
                }
            }
            BARS.set(made);
            EXTRA_META.set(extra_map);
            for (w, _) in bars() {
                ChangeWindowMessageFilterEx(w, CALLBACK, MSGFLT_ALLOW, null_mut());
                crate::drop_target::install(w);
            }
        } else {
            // refresh module flags in place by matching each existing extra HWND on its edge
            EXTRA_META.with_borrow_mut(|map| {
                for cur in map.values_mut() {
                    if let Some(&updated) = want_extra.iter().find(|p| p.edge == cur.edge) {
                        *cur = updated;
                    }
                }
            });
        }
        for (w, m) in bars() {
            if let Some(panel) = extra_of(w) {
                dock_anim::forget(w);
                crate::liquid::release(w);
                apply_opacity(w);
                let b = real_bar_extra(m, panel, edge, &want_extra);
                SetWindowPos(w, HWND_TOPMOST, b[0], b[1], b[2] - b[0], b[3] - b[1], SWP_NOACTIVATE | SWP_NOZORDER);
                if crate::placement::explorer_appbar::enabled() {
                    let s = if i18n::style::autohide() { 0 } else { workarea::strip_on_edge(m, b, panel.edge) };
                    let ok = if s > 0 { crate::placement::explorer_appbar::sync_bar(w, CALLBACK, m, panel.edge, s).is_some() } else { crate::placement::explorer_appbar::remove(w) };
                    if !ok { set_work_area(rect(tray::appbar::work_for(m, crate::placement::own_work_for(m)))); }
                }
                InvalidateRect(w, null(), 0);
                continue;
            }
            if crate::mac_dock() {
                crate::mac_glass(w);
                crate::liquid::aside(w, true);
            } else {
                if pill::on() { crate::shelf::gone(w as isize) } else { dock_anim::forget(w) } // a dock slides, the plain strip does not
                crate::liquid::release(w); // nothing to undo on a bar that had no glass
            }
            apply_opacity(w);
            let b = real_bar(m);
            let (px, py) = if pill::floats() { dock_anim::sync_home(w, b, m[3], IsWindowVisible(w) != 0) } else { (b[0], b[1]) };
            SetWindowPos(w, HWND_TOPMOST, px, py, b[2] - b[0], b[3] - b[1], SWP_NOACTIVATE);
            crate::placement::round_dock(w, b[2] - b[0], b[3] - b[1]);
            let s = strip(m, b, edge);
            let skip_spi = if crate::placement::explorer_appbar::enabled() {
                if s > 0 { crate::placement::explorer_appbar::sync_bar(w, CALLBACK, m, edge, s).is_some() } else { crate::placement::explorer_appbar::remove(w) }
            } else { false };
            if !skip_spi { set_work_area(rect(tray::appbar::work_for(m, work_edge(m, s, edge)))); }
            InvalidateRect(w, null(), 0);
        }
        // Monitors without a WinRust bar and without a visible Explorer taskbar (the primary with the main bar on another
        // monitor and "A bar on every monitor" off, or a display set to have no taskbar): give them their whole area back.
        for (m, _) in free_work_areas(&want) {
            set_work_area(rect(tray::appbar::work_for(m, m)));
        }
        update(BAR.load(Relaxed) as HWND);
    });
}
