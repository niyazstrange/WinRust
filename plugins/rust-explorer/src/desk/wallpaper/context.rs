use super::*;

/// Route context-menu keys on the desktop's native list without intercepting the rename editor.
pub unsafe fn context_key(msg: &MSG) -> bool {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{VK_APPS, VK_F10, VK_SHIFT};
    let down = matches!(msg.message, WM_KEYDOWN | WM_SYSKEYDOWN);
    if !down && !matches!(msg.message, WM_KEYUP | WM_SYSKEYUP) { return false; }
    let vk = msg.wParam as u16;
    if vk != VK_APPS && !(vk == VK_F10 && GetKeyState(VK_SHIFT as i32) < 0) { return false; }

    let list = ST.with_borrow(|st| st.list);
    let desktop = GetParent(list);
    if msg.hwnd != list && msg.hwnd != desktop { return false; }
    if down && msg.lParam & (1 << 30) == 0 {
        SendMessageW(desktop, WM_CONTEXTMENU, msg.hwnd as usize, -1);
    }
    true
}

/// The desktop's own context menu. An empty click is not an item click even if a previous selection remains.
pub unsafe fn context_menu(h: HWND, list: HWND, lp: LPARAM) {
    use windows_sys::Win32::Graphics::Gdi::ClientToScreen;
    let (row, at) = if lp == -1 {
        let mut row = -1;
        if IsWindowVisible(list) != 0 {
            row = put(list, LVM_GETNEXTITEM, usize::MAX, (LVNI_FOCUSED | LVNI_SELECTED) as isize);
            if row < 0 { row = put(list, LVM_GETNEXTITEM, usize::MAX, LVNI_SELECTED as isize); }
        }
        let mut rc = RECT { left: LVIR_LABEL as i32, ..Default::default() };
        let mut at = POINT { x: desk_sides().0 + ui::sc(12), y: desk_top() };
        if row >= 0 && put(list, LVM_GETITEMRECT, row as usize, &mut rc as *mut _ as isize) != 0 {
            if let Some(tile) = desk_alpha::scaled_tile(row) { rc = tile; }
            at = POINT { x: rc.left, y: rc.bottom };
            ClientToScreen(list, &mut at);
        } else {
            ClientToScreen(h, &mut at);
        }
        (row, at)
    } else {
        let at = POINT { x: lp as i16 as i32, y: (lp >> 16) as i16 as i32 };
        let mut hit = LVHITTESTINFO { pt: at, ..Default::default() };
        ScreenToClient(list, &mut hit.pt);
        let row = if IsWindowVisible(list) != 0 {
            let index = put(list, LVM_HITTEST, 0, &mut hit as *mut _ as isize);
            if hit.flags & (LVHT_ONITEMICON | LVHT_ONITEMLABEL | LVHT_ONITEMSTATEICON) != 0 { index } else { -1 }
        } else { -1 };
        (row, at)
    };
    if row < 0 {
        bg_menu(h, Some(at));
    } else if let Some(name) = ST.with_borrow(|st| st.rows.get(row as usize).map(|r| r.name.clone())).filter(|n| is_special_row(n)) {
        // the namespace rows and the home folder: the Shell's own menu on the address; the bin's "properties" answers from ShellExecuteEx (#1106)
        let path = PathBuf::from(&name);
        let one = std::slice::from_ref(&path);
        let extra: Vec<(u32, &str)> = can_shortcut_to_desktop(one).then_some((MENU_SHORTCUT_DESKTOP, send_to_desktop_label())).into_iter().collect();
        match sh::show(h, one, &extra, Some(at), false) {
            Ok(sh::MenuChoice::Custom(MENU_PROPERTIES)) => properties(&path),
            Ok(sh::MenuChoice::Custom(MENU_SHORTCUT_DESKTOP)) => crate::shortcuts_on_desktop(h, one),
            Ok(sh::MenuChoice::EmptyBin) => recycle::empty_from_menu(h),
            _ => {}
        }
    } else {
        if put(list, LVM_GETITEMSTATE, row as usize, LVIS_SELECTED as isize) == 0 {
            let mut item = LVITEMW { stateMask: LVIS_SELECTED | LVIS_FOCUSED, ..Default::default() };
            put(list, LVM_SETITEMSTATE, usize::MAX, &item as *const _ as isize);
            item.state = LVIS_SELECTED | LVIS_FOCUSED;
            put(list, LVM_SETITEMSTATE, row as usize, &item as *const _ as isize);
        }
        let (_, dir, paths) = selected();
        if !paths.is_empty() { item_menu(h, &dir, &paths, Some(at)); }
    }
}
