//! Frame-paced open/close fade + slide and smooth selection glide for the Visual
//! Clipboard popup (`hist/panel.rs`). Timer stops immediately once settled.

use super::now_ms;
use super::spring::{Spring, Tween};
use std::cell::RefCell;
use std::ptr::null;
use windows_sys::Win32::{
    Foundation::HWND,
    Graphics::Gdi::InvalidateRect,
    UI::WindowsAndMessaging::*,
};

pub(crate) const HIST_TIMER: usize = 2;
const FRAME_MS: u32 = 16;
const OPEN_MS: f32 = 160.0;
const CLOSE_MS: f32 = 140.0;
const SLIDE_PX: i32 = 10;

struct HistAnim {
    hwnd: HWND,
    base_x: i32,
    base_y: i32,
    fade: Option<Tween>,
    closing: bool,
    sel_spring: Spring,
    last_step_ms: u64,
    moving_sel: bool,
}

thread_local! {
    static HIST_ANIM: RefCell<Option<HistAnim>> = const { RefCell::new(None) };
}

fn alpha_and_offset(p: f32, closing: bool) -> (u8, i32) {
    let clamped = p.clamp(0.0, 1.0);
    let alpha = (clamped * 255.0).round() as u8;
    let slide = if closing { ((1.0 - clamped) * (SLIDE_PX as f32 * 0.6)) as i32 } else { ((1.0 - clamped) * SLIDE_PX as f32) as i32 };
    (alpha, slide)
}

/// Destroys any in-flight fading-out clipboard popup immediately before opening a new one.
pub(crate) unsafe fn hist_cancel_close() {
    if let Some(st) = HIST_ANIM.take() {
        KillTimer(st.hwnd, HIST_TIMER);
        if st.closing && IsWindow(st.hwnd) != 0 {
            DestroyWindow(st.hwnd);
        }
    }
}

pub(crate) unsafe fn hist_on_open(hw: HWND, x: i32, y: i32) {
    hist_cancel_close();
    let dy = crate::sc(SLIDE_PX);
    if !super::enabled() {
        SetLayeredWindowAttributes(hw, 0, 255, LWA_ALPHA);
        SetWindowPos(hw, HWND_TOPMOST, x, y, 0, 0, SWP_NOSIZE | SWP_NOACTIVATE);
        HIST_ANIM.set(Some(HistAnim { hwnd: hw, base_x: x, base_y: y, fade: None, closing: false, sel_spring: Spring::new(0.0, 28.0), last_step_ms: now_ms(), moving_sel: false }));
        return;
    }
    let now = now_ms();
    SetLayeredWindowAttributes(hw, 0, 0, LWA_ALPHA);
    SetWindowPos(hw, HWND_TOPMOST, x, y + dy, 0, 0, SWP_NOSIZE | SWP_NOACTIVATE);
    HIST_ANIM.set(Some(HistAnim { hwnd: hw, base_x: x, base_y: y, fade: Some(Tween::start(now, 0.0, 1.0, OPEN_MS)), closing: false, sel_spring: Spring::new(0.0, 28.0), last_step_ms: now, moving_sel: false }));
    SetTimer(hw, HIST_TIMER, FRAME_MS, None);
}

/// Fades out and destroys `hw` cleanly when animations are enabled; otherwise destroys immediately.
pub(crate) unsafe fn hist_request_close(hw: HWND) {
    if !super::enabled() || IsWindow(hw) == 0 {
        HIST_ANIM.take();
        KillTimer(hw, HIST_TIMER);
        DestroyWindow(hw);
        return;
    }
    let now = now_ms();
    let started = HIST_ANIM.with_borrow_mut(|slot| {
        let Some(st) = slot.as_mut().filter(|s| s.hwnd == hw) else { return false };
        if st.closing { return true; }
        let cur = st.fade.map_or(1.0, |tw| tw.sample(now).0);
        st.closing = true;
        st.moving_sel = false;
        st.fade = Some(Tween::start(now, cur, 0.0, CLOSE_MS * cur.max(0.25)));
        true
    });
    if started { SetTimer(hw, HIST_TIMER, FRAME_MS, None); } else { KillTimer(hw, HIST_TIMER); DestroyWindow(hw); }
}

pub(crate) unsafe fn hist_set_sel(hw: HWND, target: usize) {
    let t = target as f32;
    let on = super::enabled();
    let need_timer = HIST_ANIM.with_borrow_mut(|slot| {
        let Some(st) = slot.as_mut().filter(|s| s.hwnd == hw) else { return false };
        if !on { st.sel_spring.snap(t); st.moving_sel = false; return false; }
        st.sel_spring.target = t;
        st.last_step_ms = now_ms();
        st.moving_sel = !st.sel_spring.settled();
        st.moving_sel
    });
    if need_timer { SetTimer(hw, HIST_TIMER, FRAME_MS, None); }
}

/// Returns interpolated selection index for smooth border/highlight glide during paint.
pub(crate) fn hist_sel_visual(fallback: usize) -> f32 {
    if !super::enabled() { return fallback as f32; }
    HIST_ANIM.with_borrow(|slot| slot.as_ref().map_or(fallback as f32, |st| st.sel_spring.pos))
}

pub(crate) unsafe fn hist_tick(hw: HWND) {
    let now = now_ms();
    let (destroy, repaint, keep_timer) = HIST_ANIM.with_borrow_mut(|slot| {
        let Some(st) = slot.as_mut().filter(|s| s.hwnd == hw) else { return (false, false, false) };
        let mut active = false;
        let mut rep = false;
        if let Some(tw) = st.fade {
            let (p, done) = tw.sample(now);
            let (alpha, dy) = alpha_and_offset(p, st.closing);
            SetLayeredWindowAttributes(hw, 0, alpha, LWA_ALPHA);
            SetWindowPos(hw, HWND_TOPMOST, st.base_x, st.base_y + crate::sc(dy), 0, 0, SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOZORDER);
            if done {
                st.fade = None;
                if st.closing { return (true, false, false); }
            } else {
                active = true;
            }
        }
        if st.moving_sel {
            let dt = now.saturating_sub(st.last_step_ms);
            st.last_step_ms = now;
            st.moving_sel = st.sel_spring.step(dt);
            rep = true;
            active |= st.moving_sel;
        }
        (false, rep, active)
    });
    if destroy { HIST_ANIM.take(); KillTimer(hw, HIST_TIMER); DestroyWindow(hw); return; }
    if repaint { InvalidateRect(hw, null(), 0); }
    if !keep_timer { KillTimer(hw, HIST_TIMER); }
}

pub(crate) unsafe fn hist_on_destroy(hw: HWND) {
    HIST_ANIM.with_borrow_mut(|slot| if slot.as_ref().is_some_and(|s| s.hwnd == hw) { *slot = None; });
}

#[cfg(test)]
mod tests {
    use super::alpha_and_offset;

    #[test]
    fn alpha_and_offset_clamp_cleanly() {
        assert_eq!(alpha_and_offset(-0.5, false), (0, 10));
        assert_eq!(alpha_and_offset(1.0, false), (255, 0));
        assert_eq!(alpha_and_offset(1.5, true), (255, 0));
        assert_eq!(alpha_and_offset(0.0, true).0, 0);
    }
}
