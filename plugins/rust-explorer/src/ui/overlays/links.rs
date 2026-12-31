use super::*;

/// Draws the shortcut arrow over painted .lnk/.url rows and registered shell icon overlays over other rows.
pub(crate) unsafe fn draw_link_arrows_for(list: HWND, dc: HDC, cr: RECT, clip: RECT, details: bool, items: &[usize]) {
    if items.is_empty() || !non_empty_rect(clip) { return; }
    let (mut iw, mut ih) = (0, 0);
    if details {
        let himl = SendMessageW(list, LVM_GETIMAGELIST, LVSIL_SMALL as usize, 0);
        if himl != 0 { ImageList_GetIconSize(himl as _, &mut iw, &mut ih); }
        if iw <= 0 || ih <= 0 { return; }
    }
    let spacing = compact::cur();
    for &i in items {
        let Some((dir, name, link, path, has_picture)) = ST.with(|c| c.try_borrow().ok().and_then(|st| {
            let r = st.rows.get(i)?;
            if r.hdr || (this_pc(&st.dir) && !searching()) { return None; }
            let thumbs = st.thumbs && !viewmode::compact_icon() && !icons_only::on();
            Some((st.dir.clone(), r.name.clone(), crate::desk_arrow::is_shortcut_name(&r.name), crate::exact::row_path(&st.dir, &r.name), thumbs && r.thumb >= 0))
        })) else { continue; };
        let at = if details {
            let mut r = RECT { left: LVIR_BOUNDS as i32, ..std::mem::zeroed() };
            if SendMessageW(list, LVM_GETITEMRECT, i, &mut r as *mut _ as isize) != 0 && rects_intersect(r, clip) {
                let (pt, pb) = (r.top + sc(spacing.card_top), r.bottom - sc(spacing.card_bottom));
                let px = iw.min(ih);
                Some((r.left + icon_x(), (pt + pb - ih) / 2 + (ih - px), px))
            } else {
                None
            }
        } else if let Some(r) = picture(list, i, cr) && rects_intersect(r, clip) {
            let px = (r.right - r.left).min(r.bottom - r.top);
            (px > 0).then_some((r.left, r.top, px))
        } else {
            None
        };
        let Some((x, y, px)) = at else { continue; };
        let shell_drawn = if !has_picture && crate::clipcue::state(&path) != crate::clipcue::CUT {
            let target = crate::shell_badges::Target { dir: &dir, i, name: &name, path: &path };
            crate::shell_badges::draw_for(GetParent(list), dc, &target, x, y, px)
        } else {
            false
        };
        if needs_arrow_fallback(link, shell_drawn) {
            crate::desk_arrow::draw_overlay(dc, x, y, px);
        }
    }
}
