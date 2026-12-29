use super::*;

/// Label and shortcut (after a tab) of a row. Our own items can carry a shortcut too, e.g. "New folder\tCtrl+Shift+N".
pub(super) fn parts(e: &Entry) -> (&[u16], &[u16]) {
    let text = &e.label[..e.msaa_len as usize];
    if let Some(i) = text.iter().position(|&ch| ch == b'\t' as u16) {
        (&text[..i], &text[i + 1..])
    } else {
        (text, &[])
    }
}

fn accelerator(label: &[u16]) -> Option<u16> {
    let mut chars = label.iter().copied();
    while let Some(c) = chars.next() {
        if c == b'&' as u16 {
            let key = chars.next()?;
            if key != b'&' as u16 { return Some(key); }
        }
    }
    None
}

/// Native menus otherwise leave WM_MENUCHAR to the owner for themed rows with an & accelerator.
pub unsafe fn menu_char(m: HMENU, pressed: u16) -> Option<LRESULT> {
    let key = char::from_u32(pressed as u32)?.to_lowercase().next()?;
    let mut hi = None;
    let mut hits = Vec::new();
    for pos in 0..GetMenuItemCount(m).max(0) as u32 {
        let mut mi = MENUITEMINFOW { cbSize: size_of::<MENUITEMINFOW>() as u32, fMask: MIIM_DATA | MIIM_STATE, ..Default::default() };
        if GetMenuItemInfoW(m, pos, 1, &mut mi) == 0 { continue; }
        if mi.fState & MFS_HILITE != 0 { hi = Some(pos); }
        if mi.fState & MFS_DISABLED != 0 { continue; }
        let Some(e) = ours(ODT_MENU, mi.dwItemData) else { continue };
        let accel = if e.shell { accelerator(parts(e).0).and_then(|c| char::from_u32(c as u32)) } else { e.accel };
        if accel.and_then(|c| c.to_lowercase().next()) == Some(key) {
            hits.push(pos);
        }
    }
    match hits.as_slice() {
        [] => None,
        [pos] => Some((pos | MNC_EXECUTE << 16) as LRESULT),
        _ => { let p = hits.iter().find(|&&p| hi.is_none_or(|hi| p > hi)).unwrap_or(&hits[0]); Some((p | MNC_SELECT << 16) as LRESULT) }
    }
}
