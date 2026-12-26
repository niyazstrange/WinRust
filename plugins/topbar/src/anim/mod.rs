//! topbar: easing, hover/press highlights, spring transitions, reduced-motion /
//! `--no-anim` gating, and bar slide choreography (clean-room MIT / Apache-2.0).

use super::*;
mod optout;
mod panel_anim;
mod spring;
#[cfg(test)]
mod tests;

pub(crate) use optout::{apply_cli_flags, enabled, log_status};
pub(crate) use panel_anim::{
    HIST_TIMER, hist_cancel_close, hist_on_destroy, hist_on_open, hist_request_close,
    hist_sel_visual, hist_set_sel, hist_tick,
};
pub(crate) use spring::ease_out_cubic;

const DOCK_SHOW_MS: f32 = 200.0;
const DOCK_HIDE_MS: f32 = 150.0;
const DOCK_FAST_SHOW_MS: f32 = 80.0;
const DOCK_FAST_HIDE_MS: f32 = 60.0;
const BAR_SHOW_MS: f32 = 380.0;
const BAR_HIDE_MS: f32 = 240.0;
const BAR_FAST_SHOW_MS: f32 = 140.0;
const BAR_FAST_HIDE_MS: f32 = 100.0;
const BAR_TIMER_MS: u32 = 4;

/// Auto-hide slide animation speed (`Opt::HideSlide`, `topbar-hide-slide.txt`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub(crate) enum SlideSpeed { Normal = 0, Fast = 1, Off = 2 }

impl SlideSpeed {
    pub(crate) fn from_opt(v: u32) -> Self {
        match v { 1 => Self::Fast, 2 => Self::Off, _ => Self::Normal }
    }
}

pub(crate) fn slide_speed() -> SlideSpeed {
    SlideSpeed::from_opt(opt(Opt::HideSlide))
}

pub(crate) fn slide_durations_for(animations_on: bool, speed: SlideSpeed, dock: bool) -> (f32, f32) {
    if !animations_on || speed == SlideSpeed::Off { return (1.0, 1.0); }
    match (speed, dock) {
        (SlideSpeed::Fast, true) => (DOCK_FAST_SHOW_MS, DOCK_FAST_HIDE_MS),
        (SlideSpeed::Fast, false) => (BAR_FAST_SHOW_MS, BAR_FAST_HIDE_MS),
        (_, true) => (DOCK_SHOW_MS, DOCK_HIDE_MS),
        (_, false) => (BAR_SHOW_MS, BAR_HIDE_MS),
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(super) struct BarSlide {
    t0: u64,
    p0: f32,
    target: f32,
    show_ms: f32,
    hide_ms: f32,
    last_pos: Option<(i32, i32)>,
}

impl BarSlide {
    fn progress(self, now: u64) -> f32 {
        let span = (self.target - self.p0).abs();
        if span <= f32::EPSILON {
            return self.target;
        }
        let dur = span * if self.target > self.p0 { self.show_ms } else { self.hide_ms };
        let t = (now.saturating_sub(self.t0) as f32 / dur).clamp(0.0, 1.0);
        self.p0 + (self.target - self.p0) * t
    }
}

thread_local! {
    pub(super) static BAR_SLIDE: Cell<Option<BarSlide>> = const { Cell::new(None) };
    pub(super) static PRESS: Cell<(i32, u64)> = const { Cell::new((i32::MIN, 0)) };
}

pub(super) fn mix(a: u32, b: u32, t: f32) -> u32 {
    let ch = |s: u32| {
        let (x, y) = (((a >> s) & 255) as f32, ((b >> s) & 255) as f32);
        (x + (y - x) * t) as u32
    };
    ch(0) | ch(8) << 8 | ch(16) << 16
}

pub(super) fn ease(t: f32) -> f32 {
    spring::ease_in_out_smooth(t)
}

static CLOCK_EPOCH: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
const CLOCK_BASE_MS: u64 = 1_000_000;

/// Monotonic millisecond clock with 1 ms resolution (backed by QPC via `Instant`).
pub(super) unsafe fn now_ms() -> u64 {
    CLOCK_BASE_MS + CLOCK_EPOCH.get_or_init(std::time::Instant::now).elapsed().as_millis() as u64
}

pub(super) unsafe fn hv(key: i32, on: bool) -> f32 {
    let target = if on { 1.0 } else { 0.0 };
    if !enabled() {
        return target;
    }
    let now = now_ms();
    let v = HV.with_borrow_mut(|m| {
        let e = m.entry(key).or_insert((0.0, now));
        let dt = now.saturating_sub(e.1).min(50) as f32;
        e.1 = now;
        let (up, down) = if mac() { (85.0, 150.0) } else { (130.0, 180.0) };
        e.0 = if e.0 < target { (e.0 + dt / up).min(target) } else { (e.0 - dt / down).max(target) };
        e.0
    });
    if v != target {
        BUSY.set(true);
    }
    ease(v)
}

pub(super) unsafe fn glow(dc: HDC, key: i32, on: bool, r: RECT, from: u32, to: u32, rad: i32) {
    let tray = (TAPP..TAPP + 100).contains(&key);
    let to = if tray || matches!(key, LANG | CLOCK | BELL) { crate::tray::hover::color() } else { to };
    let menu = key >= 1_000_000 && fly::is_open(fly::Kind::Menu);
    let t = if tray || menu { on as u8 as f32 } else { hv(key, on) };
    let p = if tray && !on { 0.0 } else { press_t(key) };
    if t > 0.01 || p > 0.0 {
        fill(dc, r, mix(mix(from, to, t), pal().accent, 0.5 * p), rad);
    }
}

pub(super) unsafe fn press(key: i32) {
    PRESS.set((key, now_ms()));
}

pub(super) unsafe fn press_t(key: i32) -> f32 {
    if !enabled() {
        return 0.0;
    }
    let (k, t0) = PRESS.get();
    let t = now_ms().saturating_sub(t0) as f32 / 320.0;
    if k != key || t >= 1.0 {
        return 0.0;
    }
    BUSY.set(true);
    (1.0 - t) * (1.0 - t)
}

/// How far the bar sits off its resting edge (`ease_out_cubic` for snappy reveal/hide).
pub(super) fn bar_off() -> i32 {
    if leans() {
        return 0;
    }
    let p = BAR_P.get();
    let e = ease_out_cubic(p);
    ((1.0 - e) * (bar_h() + dock_gap()) as f32) as i32
}

fn leans() -> bool {
    shelf::on() && !FULLSCREEN.load(Relaxed)
}

pub(crate) fn lie(p: f32) -> f32 {
    (1.0 - p) * (1.0 - p)
}

pub(crate) fn smooth(a: f32, b: f32, x: f32) -> f32 {
    spring::ease_in_out_smooth((x - a) / (b - a))
}

thread_local! {
    static SLID_ONCE: Cell<bool> = const { Cell::new(false) };
}

fn slide_durations() -> (f32, f32) {
    slide_durations_for(enabled(), slide_speed(), mac_dock())
}

pub(super) fn bar_target() -> f32 {
    if FULLSCREEN.load(Relaxed) || ((i18n::style::autohide() || mac_dock()) && DESK_HIDE.load(Relaxed)) { 0.0 } else { 1.0 }
}

pub(super) fn bar_sliding() -> bool {
    BAR_SLIDE.get().is_some()
}

pub(super) fn should_start_slide(active: Option<BarSlide>, cur: f32, target: f32) -> bool {
    cur != target && !active.is_some_and(|s| s.target == target)
}

unsafe fn set_hi_res_timer(on: bool) {
    thread_local!(static ACTIVE: Cell<bool> = const { Cell::new(false) });
    if ACTIVE.replace(on) == on {
        return;
    }
    type TimePeriod = unsafe extern "system" fn(u32) -> u32;
    static FNS: std::sync::OnceLock<(Option<TimePeriod>, Option<TimePeriod>)> = std::sync::OnceLock::new();
    let (begin, end) = *FNS.get_or_init(|| {
        let dll = LoadLibraryW(wide("winmm.dll").as_ptr());
        if dll.is_null() { return (None, None); }
        let load = |name: &[u8]| GetProcAddress(dll, name.as_ptr()).map(|f| std::mem::transmute::<_, TimePeriod>(f));
        (load(b"timeBeginPeriod\0"), load(b"timeEndPeriod\0"))
    });
    if let Some(f) = if on { begin } else { end } {
        f(1);
    }
}

unsafe fn finish_bar_slide(hwnd: HWND) {
    BAR_SLIDE.set(None);
    set_hi_res_timer(false);
    KillTimer(hwnd, 5);
    if WIN_DIRTY.get() {
        SetTimer(hwnd, 8, 1, None);
    }
}

pub(super) unsafe fn bar_anim(hwnd: HWND) {
    let target = bar_target();
    let cur = BAR_P.get();
    if !should_start_slide(BAR_SLIDE.get(), cur, target) {
        if cur == target { finish_bar_slide(hwnd); }
        return;
    }
    let (show_ms, hide_ms) = slide_durations();
    BAR_SLIDE.set(Some(BarSlide { t0: now_ms(), p0: cur, target, show_ms, hide_ms, last_pos: None }));
    set_hi_res_timer(true);
    SetTimer(hwnd, 5, BAR_TIMER_MS, None);
}

pub(super) unsafe fn bar_step(hwnd: HWND) {
    let target = bar_target();
    let now = now_ms();
    let Some(mut slide) = BAR_SLIDE.get() else {
        KillTimer(hwnd, 5);
        set_hi_res_timer(false);
        return;
    };
    if slide.target != target {
        let (show_ms, hide_ms) = slide_durations();
        slide = BarSlide { t0: now, p0: BAR_P.get(), target, show_ms, hide_ms, last_pos: slide.last_pos };
    }
    let p = slide.progress(now);
    BAR_P.set(p);
    if mac_dock() {
        liquid::tilt(hwnd, if leans() && enabled() && slide_speed() != SlideSpeed::Off { lie(p) } else { 0.0 });
    }
    let shown = p > 0.0 && IsWindowVisible(hwnd) == 0;
    if shown { ShowWindow(hwnd, SW_SHOWNOACTIVATE); }
    let (px, py) = bar_pos();
    if shown || p == target || slide.last_pos != Some((px, py)) {
        SetWindowPos(hwnd, HWND_TOPMOST, px, py, 0, 0, SWP_NOSIZE | SWP_NOACTIVATE | if shown && !FULLSCREEN.load(Relaxed) { 0 } else { SWP_NOZORDER });
        slide.last_pos = Some((px, py));
    }
    if shown && mac_dock() {
        liquid::refresh(hwnd);
        RedrawWindow(hwnd, null(), null_mut(), RDW_INVALIDATE | if SLID_ONCE.replace(true) { 0 } else { RDW_UPDATENOW });
    }
    shelf::update();
    if mac_dock() && (shown || p == target) { mac::corner_place(hwnd); }
    if p == target {
        finish_bar_slide(hwnd);
        InvalidateRect(hwnd, null(), 0);
        if p == 0.0 { ShowWindow(hwnd, SW_HIDE); mac::corner_hide(); }
    } else {
        BAR_SLIDE.set(Some(slide));
        winrust_common::frames::next(hwnd, 5);
    }
}
