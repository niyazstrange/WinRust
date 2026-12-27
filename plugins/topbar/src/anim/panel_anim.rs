//! Frame-paced open/close fade + slide and smooth selection glide for the Visual
//! Clipboard popup (`hist/panel.rs`). Timer stops immediately once settled.
//! Tuned for visibility even over 30 fps RDP (220 ms open, 200 ms close, 18 px slide).

use super::now_ms;
use super::optout::log_event;
use super::spring::{Spring, ease_in_out_smooth};
use std::cell::RefCell;
use std::ptr::null;
use windows_sys::Win32::{
    Foundation::{GetLastError, HWND},
    Graphics::Gdi::InvalidateRect,
    UI::WindowsAndMessaging::*,
};

pub(crate) const HIST_TIMER: usize = 2;
const FRAME_MS: u32 = 16;
const OPEN_MS: f32 = 220.0;
const CLOSE_MS: f32 = 200.0;
const SLIDE_PX: i32 = 18;

struct HistAnim {
    hwnd: HWND,
    base_x: i32,
    base_y: i32,
    fade: Option<(f32, f32, f32)>, // (from, to, dur_ms)
    fade_t0: u64,
    fade_frames: u32,
    closing: bool,
    sel_spring: Spring,
    last_step_ms: u64,
    sel_frames: u32,
    moving_sel: bool,
    last_err: u32,
}

thread_local! {
    static HIST_ANIM: RefCell<Option<HistAnim>> = const { RefCell::new(None) };
}

fn alpha_and_offset(p: f32, closing: bool) -> (u8, i32) {
    let clamped = p.clamp(0.0, 1.0);
    let alpha = (clamped * 255.0).round() as u8;
    let slide = if closing { ((1.0 - clamped) * (SLIDE_PX as f32 * 0.75)) as i32 } else { ((1.0 - clamped) * SLIDE_PX as f32) as i32 };
    (alpha, slide)
}

fn sample_fade(from: f32, to: f32, t0: u64, dur_ms: f32, now: u64, closing: bool) -> (f32, bool) {
    let raw = (now.saturating_sub(t0) as f32 / dur_ms.max(1.0)).clamp(0.0, 1.0);
    if raw >= 1.0 { return (to, true); }
    let e = if closing { ease_in_out_smooth(raw) } else { super::spring::ease_out_cubic(raw) };
    (from + (to - from) * e, false)
}

unsafe fn ensure_layered(hw: HWND) -> bool {
    let ex = GetWindowLongW(hw, GWL_EXSTYLE) as u32;
    if ex & WS_EX_LAYERED != 0 {
        return true;
    }
    SetWindowLongW(hw, GWL_EXSTYLE, (ex | WS_EX_LAYERED) as i32);
    (GetWindowLongW(hw, GWL_EXSTYLE) as u32) & WS_EX_LAYERED != 0
}

unsafe fn set_alpha(hw: HWND, alpha: u8) -> (bool, u32) {
    if SetLayeredWindowAttributes(hw, 0, alpha, LWA_ALPHA) != 0 {
        (true, 0)
    } else {
        (false, GetLastError())
    }
}

/// Destroys any in-flight fading-out clipboard popup immediately before opening a new one.
pub(crate) unsafe fn hist_cancel_close() {
    if let Some(st) = HIST_ANIM.take() {
        KillTimer(st.hwnd, HIST_TIMER);
        if st.closing && IsWindow(st.hwnd) != 0 {
            ShowWindow(st.hwnd, SW_HIDE);
            DestroyWindow(st.hwnd);
        }
    }
}

pub(crate) unsafe fn hist_on_open(hw: HWND, x: i32, y: i32) {
    hist_cancel_close();
    let layered = ensure_layered(hw);
    let dy = crate::sc(SLIDE_PX);
    if !super::enabled() {
        let (a_ok, a_err) = set_alpha(hw, 255);
        SetWindowPos(hw, HWND_TOPMOST, x, y, 0, 0, SWP_NOSIZE | SWP_NOACTIVATE);
        HIST_ANIM.set(Some(HistAnim {
            hwnd: hw, base_x: x, base_y: y, fade: None, fade_t0: 0, fade_frames: 0,
            closing: false, sel_spring: Spring::new(0.0, 28.0), last_step_ms: now_ms(),
            sel_frames: 0, moving_sel: false, last_err: a_err,
        }));
        log_event(&format!("hist::open_snap layered={layered} alpha_ok={a_ok} err={a_err}"));
        return;
    }
    let now = now_ms();
    let (a0_ok, a0_err) = set_alpha(hw, 0);
    SetWindowPos(hw, HWND_TOPMOST, x, y + dy, 0, 0, SWP_NOSIZE | SWP_NOACTIVATE);
    let timer_ok = SetTimer(hw, HIST_TIMER, FRAME_MS, None) != 0;
    let timer_err = if timer_ok { 0 } else { GetLastError() };
    HIST_ANIM.set(Some(HistAnim {
        hwnd: hw, base_x: x, base_y: y, fade: Some((0.0, 1.0, OPEN_MS)),
        fade_t0: now, fade_frames: 0, closing: false, sel_spring: Spring::new(0.0, 28.0),
        last_step_ms: now, sel_frames: 0, moving_sel: false, last_err: if a0_ok { timer_err } else { a0_err },
    }));
    log_event(&format!("hist::open_start layered={layered} alpha0_ok={a0_ok} err={a0_err} timer_ok={timer_ok} timer_err={timer_err} dur_ms={OPEN_MS} slide_px={SLIDE_PX}"));
}

/// Fades out, hides, and destroys `hw` cleanly when animations are enabled; otherwise destroys immediately.
pub(crate) unsafe fn hist_request_close(hw: HWND) {
    if !super::enabled() || IsWindow(hw) == 0 {
        HIST_ANIM.take();
        KillTimer(hw, HIST_TIMER);
        ShowWindow(hw, SW_HIDE);
        DestroyWindow(hw);
        log_event("hist::close_snap");
        return;
    }
    let now = now_ms();
    let started = HIST_ANIM.with_borrow_mut(|slot| {
        let Some(st) = slot.as_mut().filter(|s| s.hwnd == hw) else { return None };
        if st.closing { return Some((0.0, 0.0, false)); }
        let cur = st.fade.map_or(1.0, |(f, t, d)| sample_fade(f, t, st.fade_t0, d, now, false).0);
        let dur = CLOSE_MS * cur.max(0.25);
        st.closing = true;
        st.moving_sel = false;
        st.fade_t0 = now;
        st.fade_frames = 0;
        st.fade = Some((cur, 0.0, dur));
        Some((cur, dur, true))
    });
    match started {
        Some((cur, dur, true)) => {
            let timer_ok = SetTimer(hw, HIST_TIMER, FRAME_MS, None) != 0;
            let timer_err = if timer_ok { 0 } else { GetLastError() };
            log_event(&format!("hist::close_start cur={cur:.2} dur_ms={dur:.0} timer_ok={timer_ok} err={timer_err}"));
            if !timer_ok {
                HIST_ANIM.take();
                ShowWindow(hw, SW_HIDE);
                DestroyWindow(hw);
            }
        }
        Some((_, _, false)) => {}
        None => {
            KillTimer(hw, HIST_TIMER);
            ShowWindow(hw, SW_HIDE);
            DestroyWindow(hw);
            log_event("hist::close_missing_state");
        }
    }
}

pub(crate) unsafe fn hist_set_sel(hw: HWND, target: usize) {
    let t = target as f32;
    let on = super::enabled();
    let need_timer = HIST_ANIM.with_borrow_mut(|slot| {
        let Some(st) = slot.as_mut().filter(|s| s.hwnd == hw) else { return false };
        if !on { st.sel_spring.snap(t); st.moving_sel = false; return false; }
        st.sel_spring.target = t;
        st.last_step_ms = now_ms();
        st.sel_frames = 0;
        st.moving_sel = !st.sel_spring.settled();
        st.moving_sel
    });
    if need_timer && SetTimer(hw, HIST_TIMER, FRAME_MS, None) == 0 {
        log_event(&format!("hist::sel_timer_err err={}", GetLastError()));
    }
}

/// Returns interpolated selection index for smooth border/highlight glide during paint.
pub(crate) fn hist_sel_visual(fallback: usize) -> f32 {
    if !super::enabled() { return fallback as f32; }
    HIST_ANIM.with_borrow(|slot| slot.as_ref().map_or(fallback as f32, |st| st.sel_spring.pos))
}

pub(crate) unsafe fn hist_tick(hw: HWND) {
    let now = now_ms();
    let (destroy, repaint, keep_timer, done_msg, sel_msg) = HIST_ANIM.with_borrow_mut(|slot| {
        let Some(st) = slot.as_mut().filter(|s| s.hwnd == hw) else { return (false, false, false, None, None) };
        let (mut active, mut rep, mut dmsg, mut smsg) = (false, false, None, None);
        if let Some((from, to, dur)) = st.fade {
            let (p, done) = sample_fade(from, to, st.fade_t0, dur, now, st.closing);
            let (alpha, dy) = alpha_and_offset(p, st.closing);
            let (a_ok, a_err) = set_alpha(hw, alpha);
            if !a_ok { st.last_err = a_err; }
            SetWindowPos(hw, HWND_TOPMOST, st.base_x, st.base_y + crate::sc(dy), 0, 0, SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOZORDER);
            st.fade_frames += 1;
            if done {
                st.fade = None;
                let elapsed = now.saturating_sub(st.fade_t0);
                let kind = if st.closing { "close_done" } else { "open_done" };
                dmsg = Some(format!("hist::{kind} frames={} elapsed_ms={elapsed} last_alpha={alpha} last_err={}", st.fade_frames, st.last_err));
                if st.closing { return (true, false, false, dmsg, None); }
            } else {
                active = true;
            }
        }
        if st.moving_sel {
            let dt = now.saturating_sub(st.last_step_ms);
            st.last_step_ms = now;
            st.moving_sel = st.sel_spring.step(dt);
            st.sel_frames += 1;
            rep = true;
            if !st.moving_sel { smsg = Some(format!("hist::sel_done frames={} target={:.0}", st.sel_frames, st.sel_spring.target)); }
            active |= st.moving_sel;
        }
        (false, rep, active, dmsg, smsg)
    });
    if let Some(m) = done_msg { log_event(&m); }
    if let Some(m) = sel_msg { log_event(&m); }
    if destroy {
        HIST_ANIM.take();
        KillTimer(hw, HIST_TIMER);
        ShowWindow(hw, SW_HIDE);
        DestroyWindow(hw);
        return;
    }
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
        assert_eq!(alpha_and_offset(-0.5, false), (0, 18));
        assert_eq!(alpha_and_offset(1.0, false), (255, 0));
        assert_eq!(alpha_and_offset(1.5, true), (255, 0));
        assert_eq!(alpha_and_offset(0.0, true).0, 0);
        assert_eq!(alpha_and_offset(0.5, false).0, 128);
        assert_eq!(alpha_and_offset(0.5, true).0, 128);
    }
}
