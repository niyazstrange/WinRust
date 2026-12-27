//! Pure easing, tween, and critically damped spring interpolation primitives
//! for frame-paced topbar transitions (clean-room MIT / Apache-2.0).

/// Cubic ease-out clamped to `[0.0, 1.0]`: fast response, gentle settle.
pub(crate) fn ease_out_cubic(t: f32) -> f32 {
    let x = t.clamp(0.0, 1.0);
    let inv = 1.0 - x;
    1.0 - inv * inv * inv
}

/// Smoothstep (`3t² - 2t³`) clamped to `[0.0, 1.0]`.
pub(crate) fn ease_in_out_smooth(t: f32) -> f32 {
    let x = t.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Wall-clock eased transition over `dur_ms` milliseconds.
#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Tween {
    t0: u64,
    from: f32,
    to: f32,
    dur_ms: f32,
}

#[cfg(test)]
impl Tween {
    pub(crate) fn start(now: u64, from: f32, to: f32, dur_ms: f32) -> Self {
        Self { t0: now, from, to, dur_ms: dur_ms.max(1.0) }
    }

    /// Samples `(value, settled)` at monotonic millisecond timestamp `now`.
    pub(crate) fn sample(self, now: u64) -> (f32, bool) {
        let raw = (now.saturating_sub(self.t0) as f32 / self.dur_ms).clamp(0.0, 1.0);
        if raw >= 1.0 {
            return (self.to, true);
        }
        (self.from + (self.to - self.from) * ease_out_cubic(raw), false)
    }
}

/// Critically damped spring (`ζ = 1`) that converges cleanly with zero overshoot
/// and snaps to `target` once within epsilon so timers always stop at rest.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Spring {
    pub(crate) pos: f32,
    pub(crate) vel: f32,
    pub(crate) target: f32,
    omega: f32,
}

impl Spring {
    /// `omega = 28.0` settles ~99% within ~180–210 ms with no bounce.
    pub(crate) fn new(initial: f32, omega: f32) -> Self {
        Self { pos: initial, vel: 0.0, target: initial, omega: omega.max(4.0) }
    }

    pub(crate) fn snap(&mut self, value: f32) {
        self.pos = value;
        self.vel = 0.0;
        self.target = value;
    }

    pub(crate) fn settled(self) -> bool {
        (self.pos - self.target).abs() < 0.002 && self.vel.abs() < 0.02
    }

    /// Advances the spring by `dt_ms` (clamped to 50 ms so stalls cannot jump).
    /// Returns `true` while still moving, `false` once settled at `target`.
    pub(crate) fn step(&mut self, dt_ms: u64) -> bool {
        let dt = (dt_ms.min(50) as f32) * 0.001;
        if dt <= 0.0 {
            return !self.settled();
        }
        let w = self.omega;
        let x = self.pos - self.target;
        let exp = (-w * dt).exp();
        let temp = (self.vel + w * x) * dt;
        self.pos = self.target + (x + temp) * exp;
        self.vel = (self.vel - w * temp) * exp;
        if self.settled() {
            self.pos = self.target;
            self.vel = 0.0;
            false
        } else {
            true
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easing_clamps_and_hits_endpoints() {
        assert_eq!(ease_out_cubic(-1.0), 0.0);
        assert_eq!(ease_out_cubic(0.0), 0.0);
        assert_eq!(ease_out_cubic(1.0), 1.0);
        assert_eq!(ease_out_cubic(2.0), 1.0);
        assert!(ease_out_cubic(0.5) > 0.5);
        assert_eq!(ease_in_out_smooth(-0.5), 0.0);
        assert!((ease_in_out_smooth(0.5) - 0.5).abs() < 1e-6);
        assert_eq!(ease_in_out_smooth(1.5), 1.0);
    }

    #[test]
    fn tween_samples_and_settles_at_duration() {
        let tw = Tween::start(1000, 0.0, 255.0, 160.0);
        let (v0, done0) = tw.sample(1000);
        assert_eq!((v0, done0), (0.0, false));
        let (vm, donem) = tw.sample(1080);
        assert!(vm > 127.5 && vm < 255.0 && !donem);
        let (v1, done1) = tw.sample(1160);
        assert_eq!((v1, done1), (255.0, true));
        assert_eq!(tw.sample(2000), (255.0, true));
    }

    #[test]
    fn spring_converges_without_overshoot_and_clamps_dt() {
        let mut s = Spring::new(0.0, 28.0);
        s.target = 100.0;
        let mut moving = true;
        for _ in 0..45 {
            moving = s.step(16);
            assert!(s.pos <= 100.001, "overshoot: {}", s.pos);
            if !moving { break; }
        }
        assert!(!moving && s.pos == 100.0 && s.vel == 0.0);

        let mut stall = Spring::new(0.0, 28.0);
        stall.target = 100.0;
        assert!(stall.step(5_000)); // clamped to 50 ms
        assert!(stall.pos > 0.0 && stall.pos < 100.0);

        stall.snap(42.0);
        assert!(stall.settled() && stall.pos == 42.0);
    }
}
