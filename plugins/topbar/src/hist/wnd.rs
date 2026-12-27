//! Clipboard history popup keyboard/search handling and WndProc.

use super::*;
use super::clipboard::*;
use super::draw::paint;
use super::layout::*;
use super::panel::*;
use super::store::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetKeyboardLayout, ToUnicodeEx};

const MAX_QUERY_CHARS: usize = 128;

unsafe fn current_hit(x: i32, y: i32) -> Option<Hit> {
    HIST.with_borrow(|v| {
        let idxs = filtered_real_indices(v);
        let refs: Vec<&Entry> = idxs.iter().map(|&i| &v[i]).collect();
        let (_, ph) = content_and_panel_h(&refs);
        let scroll = PANEL.with_borrow(|p| p.as_ref().map_or(0, |s| s.scroll));
        let has_unkept = v.iter().any(|e| !e.kept());
        hit_test(&refs, has_unkept, disk::is_enabled(), scroll, ph, x, y)
    })
}

fn view_to_real(view_idx: usize) -> Option<usize> {
    HIST.with_borrow(|v| filtered_real_indices(v).get(view_idx).copied())
}

fn selected_real() -> Option<usize> {
    let sel = PANEL.with_borrow(|p| p.as_ref().map(|st| st.sel))?;
    view_to_real(sel)
}

unsafe fn translate_key(vk: u16, scan: u16, shift: bool, altgr: bool) -> Vec<char> {
    let mut ks = [0u8; 256];
    if shift { ks[VK_SHIFT as usize] = 0x80; }
    if altgr { ks[VK_CONTROL as usize] = 0x80; ks[VK_MENU as usize] = 0x80; ks[VK_RMENU as usize] = 0x80; }
    if GetKeyState(VK_CAPITAL as i32) & 1 != 0 { ks[VK_CAPITAL as usize] = 0x01; }
    let target = PANEL.with_borrow(|p| p.as_ref().map_or(null_mut(), |s| s.target));
    let tid = if !target.is_null() && IsWindow(target) != 0 { GetWindowThreadProcessId(target, null_mut()) } else { 0 };
    let mut buf = [0u16; 8];
    let n = ToUnicodeEx(vk as u32, scan as u32, ks.as_ptr(), buf.as_mut_ptr(), buf.len() as i32, 0x4, GetKeyboardLayout(tid));
    if n > 0 { char::decode_utf16(buf[..n as usize].iter().copied()).filter_map(Result::ok).collect() } else { Vec::new() }
}

unsafe fn on_forwarded_key(hw: HWND, wp: WPARAM, lp: LPARAM) {
    let (vk, scan, mods) = (wp as u16, (lp & 0xFFFF) as u16, ((lp >> 16) & 0xFF) as u8);
    let (ctrl, shift, altgr) = (mods & 1 != 0, mods & 2 != 0, mods & 4 != 0);
    if ctrl {
        match vk {
            VK_TAB => {
                PANEL.with_borrow_mut(|p| if let Some(st) = p.as_mut() { st.cat = if shift { st.cat.prev() } else { st.cat.next() }; st.sel = 0; st.scroll = 0; });
                resize_and_repaint(hw);
            }
            VK_RETURN => if let Some(ri) = selected_real() { copy_only_index(ri); },
            0x50 => if let Some(ri) = selected_real() { HIST.with_borrow_mut(|v| toggle_pin(v, ri)); resize_and_repaint(hw); },
            VK_BACK | 0x55 => {
                PANEL.with_borrow_mut(|p| if let Some(st) = p.as_mut() { st.query.clear(); st.sel = 0; st.scroll = 0; });
                resize_and_repaint(hw);
            }
            _ => {}
        }
        return;
    }
    match vk {
        VK_ESCAPE | VK_UP | VK_DOWN | VK_HOME | VK_END | VK_PRIOR | VK_NEXT | VK_RETURN | VK_DELETE => {
            on_nav_key(hw, vk);
        }
        VK_BACK => {
            let changed = PANEL.with_borrow_mut(|p| {
                let st = p.as_mut()?;
                st.query.pop()?;
                st.sel = 0;
                st.scroll = 0;
                Some(())
            });
            if changed.is_some() {
                resize_and_repaint(hw);
            }
        }
        _ => {
            let chars = translate_key(vk, scan, shift, altgr);
            let mut changed = false;
            PANEL.with_borrow_mut(|p| {
                if let Some(st) = p.as_mut() {
                    for ch in chars {
                        if ch >= ' ' && ch != '\x7f' && st.query.chars().count() < MAX_QUERY_CHARS {
                            st.query.push(ch);
                            changed = true;
                        }
                    }
                    if changed {
                        st.sel = 0;
                        st.scroll = 0;
                    }
                }
            });
            if changed {
                resize_and_repaint(hw);
            }
        }
    }
}

unsafe fn on_nav_key(hw: HWND, vk: u16) {
    let len = HIST.with_borrow(|v| filtered_real_indices(v).len());
    match vk {
        VK_ESCAPE => close_panel_animated(),
        VK_UP if len > 0 => {
            if let Some(s) = PANEL.with_borrow_mut(|p| { let st = p.as_mut()?; st.sel = st.sel.saturating_sub(1); Some(st.sel) }) {
                ensure_visible(s);
                crate::anim::hist_set_sel(hw, s);
                InvalidateRect(hw, null(), 0);
            }
        }
        VK_DOWN if len > 0 => {
            if let Some(s) = PANEL.with_borrow_mut(|p| { let st = p.as_mut()?; st.sel = (st.sel + 1).min(len - 1); Some(st.sel) }) {
                ensure_visible(s);
                crate::anim::hist_set_sel(hw, s);
                InvalidateRect(hw, null(), 0);
            }
        }
        VK_HOME | VK_END | VK_PRIOR | VK_NEXT if len > 0 => {
            let Some(sel) = PANEL.with_borrow(|p| p.as_ref().map(|st| st.sel)) else { return };
            let to = HIST.with_borrow(|v| {
                let idxs = filtered_real_indices(v);
                let refs: Vec<&Entry> = idxs.iter().map(|&i| &v[i]).collect();
                jump(&card_spans(&refs), content_and_panel_h(&refs).1 - HEAD_H - FOOT_H, sel, vk)
            });
            PANEL.with_borrow_mut(|p| if let Some(st) = p.as_mut() { st.sel = to });
            ensure_visible(to);
            crate::anim::hist_set_sel(hw, to);
            InvalidateRect(hw, null(), 0);
        }
        VK_RETURN if len > 0 => {
            if let Some(ri) = selected_real() {
                paste_index(ri);
            }
        }
        VK_DELETE if len > 0 => {
            if let Some(ri) = selected_real() {
                HIST.with_borrow_mut(|v| { remove(v, ri); prune_disk_thumbs(v); });
                resize_and_repaint(hw);
            }
        }
        _ => {}
    }
}

unsafe fn scroll_by(hw: HWND, delta: i32) {
    HIST.with_borrow(|v| {
        let idxs = filtered_real_indices(v);
        let refs: Vec<&Entry> = idxs.iter().map(|&i| &v[i]).collect();
        let (_, ph) = content_and_panel_h(&refs);
        let ms = max_scroll(&refs, ph);
        PANEL.with_borrow_mut(|p| if let Some(st) = p.as_mut() { st.scroll = st.scroll.saturating_add(delta).clamp(0, ms); });
    });
    InvalidateRect(hw, null(), 0);
}

pub(super) unsafe extern "system" fn proc(hw: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let x = (lp & 0xffff) as i16 as i32;
    let y = ((lp >> 16) & 0xffff) as i16 as i32;
    match msg {
        WM_ERASEBKGND => 1,
        WM_PAINT => { paint(hw); 0 }
        WM_MOUSEACTIVATE => MA_NOACTIVATE as LRESULT,
        WM_TIMER if wp == crate::anim::HIST_TIMER => { crate::anim::hist_tick(hw); 0 }
        WM_TIMER if wp == CLOSE_TIMER => {
            let (dragging, target) = PANEL.with_borrow(|p| p.as_ref().map_or((false, null_mut()), |s| (s.dragging, s.target)));
            let fg = GetForegroundWindow();
            if !fg.is_null() && fg != target && !target.is_null() && crate::layout_state::pid_of(target) != std::process::id() {
                close_panel_animated();
                return 0;
            }
            if clicked() && !dragging {
                let mut pt: POINT = zeroed();
                let mut rc: RECT = zeroed();
                if GetCursorPos(&mut pt) != 0 && GetWindowRect(hw, &mut rc) != 0 && PtInRect(&rc, pt) == 0 {
                    close_panel_animated();
                }
            }
            0
        }
        KEY => { on_forwarded_key(hw, wp, lp); 0 }
        WM_MOUSEMOVE => {
            let hit = current_hit(x, y);
            let mut need_paint = false;
            PANEL.with_borrow_mut(|p| if let Some(st) = p.as_mut() {
                if !st.tracking {
                    let mut tme = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: hw, dwHoverTime: 0 };
                    TrackMouseEvent(&mut tme);
                    st.tracking = true;
                }
                if st.hover != hit { st.hover = hit; need_paint = true; }
            });
            if need_paint { InvalidateRect(hw, null(), 0); }
            0
        }
        crate::WM_MOUSELEAVE => {
            PANEL.with_borrow_mut(|p| if let Some(st) = p.as_mut() { st.tracking = false; st.hover = None; });
            InvalidateRect(hw, null(), 0);
            0
        }
        WM_LBUTTONDOWN => {
            if current_hit(x, y).is_none() && y < crate::sc(SEARCH_Y) {
                ReleaseCapture();
                PANEL.with_borrow_mut(|p| if let Some(st) = p.as_mut() { st.dragging = true; });
                SendMessageW(hw, WM_NCLBUTTONDOWN, HTCAPTION as WPARAM, 0);
                PANEL.with_borrow_mut(|p| if let Some(st) = p.as_mut() { st.dragging = false; });
            }
            0
        }
        WM_LBUTTONUP => {
            match current_hit(x, y) {
                Some(Hit::Close) => close_panel_animated(),
                Some(Hit::Toggle) => { disk::set_enabled(!disk::is_enabled()); resize_and_repaint(hw); }
                Some(Hit::Clear) => { HIST.with_borrow_mut(|v| { clear(v); prune_disk_thumbs(v); }); resize_and_repaint(hw); }
                Some(Hit::Tab(cat)) => {
                    PANEL.with_borrow_mut(|p| if let Some(st) = p.as_mut() { st.cat = cat; st.sel = 0; st.scroll = 0; });
                    resize_and_repaint(hw);
                }
                Some(Hit::Remove(i)) => if let Some(ri) = view_to_real(i) {
                    HIST.with_borrow_mut(|v| { remove(v, ri); prune_disk_thumbs(v); });
                    resize_and_repaint(hw);
                },
                Some(Hit::Protect(i)) => if let Some(ri) = view_to_real(i) {
                    HIST.with_borrow_mut(|v| toggle_protection(v, ri));
                    resize_and_repaint(hw);
                },
                Some(Hit::Pin(i)) => if let Some(ri) = view_to_real(i) {
                    HIST.with_borrow_mut(|v| toggle_pin(v, ri));
                    resize_and_repaint(hw);
                },
                Some(Hit::Card(i)) => if let Some(ri) = view_to_real(i) { paste_index(ri); },
                None => {}
            }
            0
        }
        WM_RBUTTONUP => {
            match current_hit(x, y) {
                Some(Hit::Protect(i)) => if let Some(ri) = view_to_real(i) { HIST.with_borrow_mut(|v| toggle_protection(v, ri)); resize_and_repaint(hw); },
                Some(Hit::Card(i) | Hit::Pin(i) | Hit::Remove(i)) => if let Some(ri) = view_to_real(i) { HIST.with_borrow_mut(|v| toggle_pin(v, ri)); resize_and_repaint(hw); },
                _ => {}
            }
            0
        }
        WM_MBUTTONUP => {
            if let Some(Hit::Card(i) | Hit::Pin(i) | Hit::Remove(i) | Hit::Protect(i)) = current_hit(x, y) {
                if let Some(ri) = view_to_real(i) { HIST.with_borrow_mut(|v| { remove(v, ri); prune_disk_thumbs(v); }); resize_and_repaint(hw); }
            }
            0
        }
        WM_MOUSEWHEEL => { scroll_by(hw, -((wp >> 16) as i16 as i32) / 3); 0 }
        winrust_common::touch::WM_GESTURENOTIFY => { winrust_common::touch::allow_vertical_pan(hw); DefWindowProcW(hw, msg, wp, lp) }
        winrust_common::touch::WM_GESTURE => match winrust_common::touch::vertical_pan_logical(hw, lp, crate::sc(96).max(96) as u32) {
            Some(dy) => { if dy != 0 { scroll_by(hw, dy); } 0 }
            None => DefWindowProcW(hw, msg, wp, lp),
        },
        WM_KEYDOWN => { on_nav_key(hw, wp as u16); 0 }
        WM_DESTROY => {
            crate::anim::hist_on_destroy(hw);
            PANEL.with_borrow_mut(|p| if p.as_ref().is_some_and(|s| s.hwnd == hw) { *p = None; PANEL_HW.store(0, Ordering::SeqCst); });
            0
        }
        _ => DefWindowProcW(hw, msg, wp, lp),
    }
}

