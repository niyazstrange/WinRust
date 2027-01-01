use super::*;

pub(crate) fn on_nav_tree(generation: u32, key: String, dirs: Vec<PathBuf>) {
    let changed = TREE.with_borrow_mut(|t| t.apply_children(generation, &key, dirs));
    if changed {
        nav_refresh();
    }
}

/// Keyboard navigation for the left pane: Up/Down move, Right expands/enters child, Left collapses/jumps to parent, Enter opens.
pub(crate) unsafe fn on_nav_keydown(h: HWND, vk: u16) -> bool {
    let rows_len = NAV.with_borrow(|n| n.len());
    if rows_len == 0 {
        return false;
    }
    let cur = NAVHOT.get();
    match vk {
        VK_DOWN | VK_UP => {
            let step: isize = if vk == VK_DOWN { 1 } else { -1 };
            let mut next = if cur < 0 { if step > 0 { 0 } else { rows_len as isize - 1 } } else { cur as isize + step };
            NAV.with_borrow(|n| {
                while next >= 0 && (next as usize) < n.len() {
                    if n[next as usize].sec.is_none() {
                        NAVHOT.set(next as i32);
                        InvalidateRect(h, ptr::null(), 0);
                        return;
                    }
                    next += step;
                }
            });
            true
        }
        VK_RIGHT if cur >= 0 => {
            let info = NAV.with_borrow(|n| {
                let i = cur as usize;
                let it = n.get(i)?;
                let next_is_child = n.get(i + 1).is_some_and(|c| c.depth > it.depth);
                Some((it.path.clone(), row_expandable(it), next_is_child))
            });
            if let Some((path, exp, next_is_child)) = info {
                if exp {
                    if !is_expanded(&path) {
                        set_node_expanded(h, &path, true);
                    } else if next_is_child {
                        NAVHOT.set(cur + 1);
                        InvalidateRect(h, ptr::null(), 0);
                    }
                }
            }
            true
        }
        VK_LEFT if cur >= 0 => {
            let info = NAV.with_borrow(|n| {
                let i = cur as usize;
                let it = n.get(i)?;
                let parent = if it.depth > 0 {
                    (0..i).rev().find(|&p| n[p].sec.is_none() && n[p].depth < it.depth)
                } else {
                    None
                };
                Some((it.path.clone(), row_expandable(it), parent))
            });
            if let Some((path, exp, parent)) = info {
                if exp && is_expanded(&path) {
                    set_node_expanded(h, &path, false);
                } else if let Some(p) = parent {
                    NAVHOT.set(p as i32);
                    InvalidateRect(h, ptr::null(), 0);
                }
            }
            true
        }
        VK_RETURN if cur >= 0 => {
            let is_row = NAV.with_borrow(|n| n.get(cur as usize).is_some_and(|it| it.sec.is_none()));
            if is_row {
                PostMessageW(GetParent(h), crate::wm::WM_UI, 20, cur as isize);
            }
            true
        }
        _ => false,
    }
}
