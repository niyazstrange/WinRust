use super::*;

/// Forward popup initialization and drawing back to the Shell, including dynamic submenus.
/// Clones the COM interfaces out of TLS before invoking them so nested Shell callbacks cannot re-enter RefCell.
pub fn menu_msg(m: u32, wp: usize, lp: isize) -> Option<isize> {
    let active = MENU_MESSAGES.with_borrow(|c| c.clone());
    if active.is_empty() { return None; }
    unsafe {
        match m {
            crate::WM_DRAWITEM | crate::WM_MEASUREITEM => {
                let item_id = (lp != 0).then(|| if m == crate::WM_DRAWITEM {
                    (*(lp as *const windows_sys::Win32::UI::Controls::DRAWITEMSTRUCT)).itemID
                } else {
                    (*(lp as *const windows_sys::Win32::UI::Controls::MEASUREITEMSTRUCT)).itemID
                });
                let target = item_id.and_then(|id| active.iter().find(|h| (h.first..=h.last).contains(&id)))
                    .or_else(|| (active.len() == 1).then(|| &active[0]))?;
                target.msg.dispatch(m, wp, lp, 1)
            }
            crate::WM_MENUCHAR => active.iter().find_map(|h| h.msg.dispatch(m, wp, lp, 0).filter(|&r| r != 0)),
            crate::WM_INITMENUPOPUP if active.len() > 1 => {
                let popup = HMENU(wp as *mut c_void);
                let mut owns = vec![false; active.len()];
                for pos in 0..GetMenuItemCount(Some(popup)).max(0) as u32 {
                    let id = GetMenuItemID(popup, pos as i32);
                    if id != u32::MAX {
                        for (i, h) in active.iter().enumerate() {
                            if (h.first..=h.last).contains(&id) { owns[i] = true; }
                        }
                    }
                }
                let any_owner = owns.iter().any(|&b| b);
                let mut res = None;
                for (i, h) in active.iter().enumerate() {
                    if !any_owner || owns[i] {
                        if let Some(r) = h.msg.dispatch(m, wp, lp, 0) {
                            res = Some(r);
                        }
                    }
                }
                res
            }
            _ => active.iter().find_map(|h| h.msg.dispatch(m, wp, lp, 0)),
        }
    }
}
