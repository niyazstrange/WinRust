use super::*;

pub(in super::super) fn entry_contains_id(entries: &[ShellEntry], id: u32) -> bool {
    entries.iter().any(|e| match e {
        ShellEntry::Item { id: item_id, .. } => *item_id == id,
        ShellEntry::Submenu { items, .. } => entry_contains_id(items, id),
        ShellEntry::Sep => false,
    })
}

pub(super) unsafe fn append_entries(menu: HMENU, entries: &[ShellEntry]) {
    for entry in entries {
        match entry {
            ShellEntry::Sep => { let _ = unsafe { AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null()) }; }
            ShellEntry::Item { id, text, checked } => {
                let t: Vec<u16> = text.encode_utf16().chain([0]).collect();
                let flags = if *checked { MF_STRING | MF_CHECKED } else { MF_STRING };
                let _ = unsafe { AppendMenuW(menu, flags, *id as usize, PCWSTR(t.as_ptr())) };
            }
            ShellEntry::Submenu { text, items } => {
                if let Ok(sub) = unsafe { CreatePopupMenu() } {
                    unsafe { append_entries(sub, items); }
                    let t: Vec<u16> = text.encode_utf16().chain([0]).collect();
                    let _ = unsafe { AppendMenuW(menu, MF_POPUP, sub.0 as usize, PCWSTR(t.as_ptr())) };
                }
            }
        }
    }
}

/// Prepends `entries` (plus a trailing separator) at the top of `menu` so desktop View/Sort/Refresh/Paste
/// sit where `SHELLDLL_DefView` places them in Windows Explorer.
pub(in super::super) unsafe fn insert_top_entries(menu: HMENU, entries: &[ShellEntry]) {
    if entries.is_empty() { return; }
    let mut pos = 0u32;
    for entry in entries {
        match entry {
            ShellEntry::Sep => { let _ = unsafe { InsertMenuW(menu, pos, MF_BYPOSITION | MF_SEPARATOR, 0, PCWSTR::null()) }; }
            ShellEntry::Item { id, text, checked } => {
                let t: Vec<u16> = text.encode_utf16().chain([0]).collect();
                let flags = MF_BYPOSITION | MF_STRING | if *checked { MF_CHECKED } else { MENU_ITEM_FLAGS(0) };
                let _ = unsafe { InsertMenuW(menu, pos, flags, *id as usize, PCWSTR(t.as_ptr())) };
            }
            ShellEntry::Submenu { text, items } => {
                if let Ok(sub) = unsafe { CreatePopupMenu() } {
                    unsafe { append_entries(sub, items); }
                    let t: Vec<u16> = text.encode_utf16().chain([0]).collect();
                    let _ = unsafe { InsertMenuW(menu, pos, MF_BYPOSITION | MF_POPUP, sub.0 as usize, PCWSTR(t.as_ptr())) };
                }
            }
        }
        pos += 1;
    }
    let _ = unsafe { InsertMenuW(menu, pos, MF_BYPOSITION | MF_SEPARATOR, 0, PCWSTR::null()) };
}

pub(super) unsafe fn item_label(menu: HMENU, pos: u32) -> String {
    let mut b = [0u16; 256];
    let n = unsafe { GetMenuStringW(menu, pos, Some(&mut b), MF_BYPOSITION) };
    String::from_utf16_lossy(&b[..n.max(0) as usize]).replace('&', "").trim().to_lowercase()
}

pub(super) unsafe fn collect_top_level(cm: &IContextMenu, menu: HMENU, first: u32, last: u32) -> (HashSet<String>, HashSet<String>) {
    let (mut submenus, mut verbs) = (HashSet::new(), HashSet::new());
    let count = unsafe { GetMenuItemCount(Some(menu)).max(0) as u32 };
    for pos in 0..count {
        let mut mi = MENUITEMINFOW { cbSize: size_of::<MENUITEMINFOW>() as u32, fMask: MIIM_FTYPE | MIIM_ID | MIIM_SUBMENU, ..Default::default() };
        if unsafe { GetMenuItemInfoW(menu, pos, true, &mut mi) }.is_err() { continue; }
        if (mi.fType.0 & MFT_SEPARATOR.0) != 0 { continue; }
        if !mi.hSubMenu.is_invalid() {
            let lbl = unsafe { item_label(menu, pos) };
            if !lbl.is_empty() { submenus.insert(lbl); }
        } else if (first..=last).contains(&mi.wID) && is_plain_command(mi.fType.0, false, mi.wID)
            && let Some(v) = command_verb_offset(cm, (mi.wID - first) as usize)
            && !v.is_empty()
        {
            verbs.insert(v);
        }
    }
    (submenus, verbs)
}

pub(super) unsafe fn dedup_secondary(cm: &IContextMenu, menu: HMENU, sec_start: u32, seen_submenus: &HashSet<String>, seen_verbs: &HashSet<String>) {
    let count = unsafe { GetMenuItemCount(Some(menu)).max(0) as u32 };
    for pos in (sec_start..count).rev() {
        let mut mi = MENUITEMINFOW { cbSize: size_of::<MENUITEMINFOW>() as u32, fMask: MIIM_FTYPE | MIIM_ID | MIIM_SUBMENU, ..Default::default() };
        if unsafe { GetMenuItemInfoW(menu, pos, true, &mut mi) }.is_err() { continue; }
        if (mi.fType.0 & MFT_SEPARATOR.0) != 0 { continue; }
        let dup_submenu = !mi.hSubMenu.is_invalid() && {
            let lbl = unsafe { item_label(menu, pos) };
            !lbl.is_empty() && seen_submenus.contains(&lbl)
        };
        let dup_verb = mi.hSubMenu.is_invalid()
            && (SECONDARY_FIRST..=SECONDARY_LAST).contains(&mi.wID)
            && is_plain_command(mi.fType.0, false, mi.wID)
            && command_verb_offset(cm, (mi.wID - SECONDARY_FIRST) as usize).is_some_and(|v| !v.is_empty() && seen_verbs.contains(&v));
        if dup_submenu || dup_verb {
            let _ = unsafe { DeleteMenu(menu, pos, MF_BYPOSITION) };
        }
    }
}

pub(super) unsafe fn collapse_separators(menu: HMENU) {
    let is_sep = |pos: u32| -> bool {
        let mut mi = MENUITEMINFOW { cbSize: size_of::<MENUITEMINFOW>() as u32, fMask: MIIM_FTYPE, ..Default::default() };
        unsafe { GetMenuItemInfoW(menu, pos, true, &mut mi).is_ok() && (mi.fType.0 & MFT_SEPARATOR.0) != 0 }
    };
    let mut prev_sep = true;
    let mut pos = 0u32;
    while (pos as i32) < unsafe { GetMenuItemCount(Some(menu)).max(0) } {
        if is_sep(pos) {
            if prev_sep {
                let _ = unsafe { DeleteMenu(menu, pos, MF_BYPOSITION) };
                continue;
            }
            prev_sep = true;
        } else {
            prev_sep = false;
        }
        pos += 1;
    }
    while let count = unsafe { GetMenuItemCount(Some(menu)) } && count > 0 && is_sep((count - 1) as u32) {
        let _ = unsafe { DeleteMenu(menu, (count - 1) as u32, MF_BYPOSITION) };
    }
}
