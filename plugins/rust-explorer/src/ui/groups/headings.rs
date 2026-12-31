use super::*;

/// Builds the heading rows from the groups' boxes: `found` holds `(bucket, group top, folded, band bottom)` in any
/// order. Each row starts at its group's top and is one `row_h` tall, clamped by the next group and the view's bottom.
#[cfg(test)]
pub(crate) fn heading_rows(mut found: Vec<(usize, i32, bool, i32)>, right: i32, client_bottom: i32, row_h: i32) -> Vec<(usize, RECT, bool)> {
    found.sort_by_key(|f| f.1);
    let mut out = Vec::with_capacity(found.len());
    for i in 0..found.len() {
        let (b, top, folded, natural) = found[i];
        let limit = found.get(i + 1).map_or(client_bottom, |n| n.1).min(client_bottom);
        let bottom = (top + row_h).min(limit).max(natural.min(limit));
        if bottom > top { out.push((b, rc(0, top, right, bottom), folded)); }
    }
    out
}

/// Number of the group whose heading is at client point `(x, y)` of the grouped icon list, if any.
pub(crate) unsafe fn heading_at(list: HWND, x: i32, y: i32) -> Option<usize> {
    heading_bands(list, false).into_iter().find(|(_, band, _, _)| y >= band.top && y < band.bottom && x >= band.left && x < band.right).map(|(b, _, _, _)| b)
}

/// Invalidates only the heading band of group `b` on `list` (avoids full-list repaints on heading hover changes).
pub(crate) unsafe fn invalidate_heading(list: HWND, b: isize) {
    if b < 0 || list.is_null() { return; }
    if let Some((_, r, _, _)) = heading_bands(list, false).into_iter().find(|(id, _, _, _)| *id as isize == b) {
        InvalidateRect(list, &r, 0);
    } else {
        InvalidateRect(list, ptr::null(), 0);
    }
}

/// Paints a group heading in one style for both views: a chevron (folded / unfolded), the title in the accent colour,
/// a hairline underneath and the soft hover tint. Uses the full logical heading rectangle `area` so partial clipping
/// at the viewport edge never shifts the chevron, text, or separator line during scrolling.
pub(crate) unsafe fn draw_group_heading(dc: HDC, area: RECT, title: &str, folded: bool, hot: bool) {
    let bg = listbg();
    fill_rect_solid(dc, &area, bg);
    if hot { fill(dc, area, mix(bg, pal().text, 0.055), 0); }
    SetBkMode(dc, TRANSPARENT as i32);
    let h = area.bottom - area.top;
    let x0 = area.left + sc(14);
    let glyph = kept_font(11, 400, winrust_common::style::icon_face()) as HFONT;
    let ofg = SelectObject(dc, glyph);
    text(dc, if folded { "\u{E76C}" } else { "\u{E70D}" }, rc(x0, area.top + sc(7).min((h - sc(23)).max(0)), x0 + sc(18), area.bottom), pal().dim, DT_LEFT);
    SelectObject(dc, ofg);
    let of = SelectObject(dc, list_fonts().0 as HFONT);
    text(dc, title, rc(x0 + sc(20), area.top + sc(8).min((h - sc(22)).max(0)), area.right, area.bottom), pal().accent, DT_LEFT);
    SelectObject(dc, of);
    fill(dc, rc(area.left + sc(16), area.bottom - 1, area.right - sc(16), area.bottom), pal().line, 0);
}

/// Replace the clipped portion of an expanded label with complete lines and an ellipsis.
/// The native item keeps its text for editing, tooltips and accessibility.
pub(super) unsafe fn draw_bounded_label(list: HWND, cd: &NMLVCUSTOMDRAW) {
    let dc = cd.nmcd.hdc;
    let i = cd.nmcd.dwItemSpec;
    let mut label = RECT { left: LVIR_LABEL as i32, ..Default::default() };
    if SendMessageW(list, LVM_GETITEMRECT, i, &mut label as *mut _ as isize) == 0 { return; }
    let Some((_, band, _, _)) = heading_bands(list, false).into_iter()
        .find(|(_, r, _, _)| label.top < r.top && r.top < label.bottom) else { return };
    let mut name = [0u16; 260];
    let mut item: LVITEMW = std::mem::zeroed();
    item.pszText = name.as_mut_ptr();
    item.cchTextMax = name.len() as i32;
    let len = SendMessageW(list, LVM_GETITEMTEXTW, i, &mut item as *mut _ as isize);
    if len <= 0 { return; }
    let saved = SaveDC(dc);
    if saved == 0 { return; }
    SelectObject(dc, SendMessageW(list, WM_GETFONT, 0, 0) as _);
    label.bottom = band.top;
    // The draw flags can still say selected after Ctrl+Space leaves only keyboard focus.
    let selected = SendMessageW(list, LVM_GETITEMSTATE, i, LVIS_SELECTED as isize) as u32 & LVIS_SELECTED != 0;
    fill_rect_solid(dc, &label, card_bg(selected, false, GetFocus() == list));
    SetTextColor(dc, pal().text);
    SetBkMode(dc, TRANSPARENT as i32);
    DrawTextW(dc, name.as_ptr(), len as i32, &mut label, DT_NOPREFIX | DT_CENTER | DT_WORDBREAK | DT_EDITCONTROL | DT_END_ELLIPSIS);
    RestoreDC(dc, saved);
}
