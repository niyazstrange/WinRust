use super::*;

/// Removes tab `i` after it was dropped on another explorer window: the listing shows the next tab, or the window
/// closes when it was the last one.
pub(crate) fn tab_give(h: HWND, i: usize) {
    let (count, active) = ST.with_borrow(|st| (st.tabs.len(), st.active));
    if i >= count { return; }
    if count == 1 {
        unsafe { SendMessageW(h, WM_CLOSE, 0, 0) };
        return;
    }
    let (tab, was_active) = ST.with_borrow_mut(|st| {
        st.tabs.remove(i);
        st.active = if i < active { active - 1 } else { active.min(st.tabs.len() - 1) };
        (st.tab, i == active)
    });
    ui::on_tab_removed(i, was_active);
    if was_active {
        closed::show_active(h);
    } else {
        tab_text(tab, 0, "", false);
    }
}

/// Takes tab `i` out of the tab bar into a new explorer window (a drag below or outside the tab bar).
pub(crate) fn tab_detach(h: HWND, i: usize) {
    let dir = ST.with_borrow(|st| (st.tabs.len() > 1).then(|| st.tabs.get(i).map(|t| t.dir.clone())).flatten());
    let Some(dir) = dir else { return };
    if !spawn_new_window(h, &dir) { return; }
    let (tab, was_active) = ST.with_borrow_mut(|st| {
        st.tabs.remove(i);
        let before = st.active;
        st.active = if i < before { before - 1 } else { before.min(st.tabs.len() - 1) };
        (st.tab, i == before)
    });
    ui::on_tab_removed(i, was_active);
    if was_active {
        closed::show_active(h);
    } else {
        tab_text(tab, 0, "", false);
    }
}
