use super::*;

/// Keyboard equivalent of a right click on the selected row, placed near that row.
pub(super) unsafe fn open_selected_menu(h: HWND) {
    finish_ime(h);
    let (row, x, y) = st(|s| {
        let p = |v: i32| (v as f32 * s.scale).round() as i32;
        (s.sel, p(W / 3), p(history_h(s) + INPUT_H + PAD + (s.sel.saturating_sub(s.top)) as i32 * ROW_H + ROW_H / 2))
    });
    if st(|s| s.rename.is_none() && s.purge.is_none() && s.results.get(row).is_some_and(|r| s.run || quick::split(r).is_none())) { open_menu(h, row, x, y); }
}
