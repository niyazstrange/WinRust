use super::*;

/// Sorts the rows with the selection and the focus kept on the same items (by name), so the chosen rows stay chosen when
/// they move. The rows of folded groups take part too (they are in `hidden`). Returns the number of rows.
pub(super) fn resort(list: HWND, col: usize, asc: bool) -> usize {
    let (sel, range) = ST.with_borrow(|st| {
        let mut sel = std::collections::HashSet::new();
        let mut i = -1isize;
        loop {
            i = put(st.list, LVM_GETNEXTITEM, i as usize, LVNI_SELECTED as isize);
            let Some(r) = usize::try_from(i).ok().and_then(|i| st.rows.get(i)) else { break };
            if !r.hdr { sel.insert(r.name.clone()); }
        }
        (sel, RangeAnchor::capture(st))
    });
    let mut item: LVITEMW = unsafe { std::mem::zeroed() };
    item.stateMask = LVIS_SELECTED | LVIS_FOCUSED; // the old indices hold other rows now
    put(list, LVM_SETITEMSTATE, usize::MAX, &item as *const _ as isize);
    let n = ST.with_borrow_mut(|st| sort_and_regroup(st, col, asc));
    let (focus_idx, mark_idx) = ST.with_borrow(|st| range.indices(&st.rows));
    let mut first = None;
    ST.with_borrow(|st| {
        for (i, r) in st.rows.iter().enumerate() {
            let is_focus = Some(i) == focus_idx;
            let state = (if !r.hdr && sel.contains(&r.name) { LVIS_SELECTED } else { 0 })
                | (if is_focus { LVIS_FOCUSED } else { 0 });
            if state == 0 { continue; }
            first.get_or_insert(i);
            item.stateMask = state;
            item.state = state;
            put(list, LVM_SETITEMSTATE, i, &item as *const _ as isize);
        }
    });
    put(list, LVM_SETSELECTIONMARK, 0, mark_idx.or(first).map_or(-1, |i| i as isize));
    n
}

/// Sorts what the list shows by a column, as a click on its header asks; search results stay too.
pub(crate) fn sort_column(h: HWND, list: HWND, c: usize, asc: bool) {
    SORT_COL.store(c, Relaxed);
    SORT_ASC.store(asc, Relaxed);
    if !desk() && !ui::searching() { folders::remember_sort(h, &cur_dir()); }
    let n = resort(list, c, asc);
    unsafe { ui::measure_columns(list, true) }; // the sort arrow moved: keep the widths the user set, widen if the arrow needs it
    unsafe { InvalidateRect(put(list, LVM_GETHEADER, 0, 0) as HWND, ptr::null(), 0) }; // the header repaints only the clicked column by itself
    // a new era would also stop a search still streaming in
    if !search_live() { pictures::renumber(); }
    if ST.with_borrow(|st| st.thumbs) && !viewmode::list() { unsafe { ui::thumb_spacing(list) }; } // rows moved: fit their labels again
    put(list, LVM_REDRAWITEMS, 0, n as isize - 1);
    if c == 3 && !desk() { calc_dir_folder_sizes(h, true, None); }
    if c == sort_extra::DURATION_COL && !desk() { sort_extra::ensure_durations(h); }
    if !desk() { unsafe { ui::status_dirty(h) }; } // it names the sort order
}
