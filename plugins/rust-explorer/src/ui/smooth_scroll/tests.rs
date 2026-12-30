use super::*;

fn run_to_idle(s: &mut SmoothScroll, dt_ms: f32, row_snap: Option<i32>) -> Vec<i32> {
    let mut steps = Vec::new();
    for _ in 0..200 {
        if !s.is_active() { break; }
        steps.push(s.step(dt_ms, row_snap));
    }
    assert!(!s.is_active(), "scroll must finish in finite frames: {s:?}");
    steps
}

#[test]
fn pixel_mode_converges_exactly_without_overshoot() {
    for (delta, lines, row_h, expected) in [(-120, 3, 40, 120i32), (120, 3, 40, -120), (-240, 3, 40, 240)] {
        let mut s = SmoothScroll::default();
        s.add(delta, lines, row_h);
        let steps = run_to_idle(&mut s, 16.0, None);
        assert!(steps.len() > 2, "must animate across multiple frames: {steps:?}");
        let mut sum = 0;
        for v in &steps {
            assert!(*v == 0 || v.signum() == expected.signum(), "no wrong-way step: {v} in {steps:?}");
            sum += *v;
            assert!(sum.abs() <= expected.abs(), "no overshoot: partial {sum} vs {expected}");
        }
        assert_eq!(sum, expected, "exact convergence: {steps:?}");
    }
}

#[test]
fn details_row_snap_steps_whole_rows_to_exact_target() {
    for (delta, expected_rows) in [(-120, 3), (120, -3), (-240, 6)] {
        let row_h = 40;
        let expected_px = expected_rows * row_h;
        let mut s = SmoothScroll::default();
        s.add(delta, 3, row_h);
        let steps = run_to_idle(&mut s, 16.0, Some(row_h));
        let non_zero: Vec<i32> = steps.iter().copied().filter(|&v| v != 0).collect();
        assert!(non_zero.len() >= 3, "must step across multiple frames, not one hop: {steps:?}");
        let mut sum = 0;
        for v in &steps {
            assert_eq!(*v % row_h, 0, "every Details step is a whole row: {v}");
            assert!(*v == 0 || v.signum() == expected_px.signum(), "no wrong-way step: {v}");
            sum += *v;
            assert!(sum.abs() <= expected_px.abs(), "no overshoot: {sum} vs {expected_px}");
        }
        assert_eq!(sum, expected_px, "exact row convergence: {steps:?}");
    }
}

#[test]
fn direction_reversal_resets_opposite_momentum_immediately() {
    let mut s = SmoothScroll::default();
    s.add(-120, 3, 40);
    let first = s.step(16.0, None);
    assert!(first > 0);
    assert!(s.remaining_px() > 0.0);

    // reverse upward: old downward momentum is dropped immediately
    s.add(120, 3, 40);
    assert_eq!(s.remaining_px(), -120.0);
    let steps = run_to_idle(&mut s, 16.0, None);
    assert!(steps[0] < 0, "first frame after reversal moves upward: {steps:?}");
    assert_eq!(steps.iter().sum::<i32>(), -120);

    // same in Details row-snap mode
    let mut d = SmoothScroll::default();
    d.add(-120, 3, 40);
    assert_eq!(d.step(16.0, Some(40)), 40);
    d.add(120, 3, 40);
    let d_steps = run_to_idle(&mut d, 16.0, Some(40));
    assert_eq!(d_steps[0], -40);
    assert_eq!(d_steps.iter().sum::<i32>(), -120);
}

#[test]
fn cancel_clears_pending_motion_and_small_deltas_finish_cleanly() {
    let mut s = SmoothScroll::default();
    s.add(-120, 3, 40);
    assert!(s.is_active());
    s.cancel();
    assert!(!s.is_active());
    assert_eq!(s.remaining_px(), 0.0);
    assert_eq!(s.step(16.0, None), 0);

    // sub-row touchpad delta terminates cleanly without overshoot or drift
    let mut small = SmoothScroll::default();
    small.add(-20, 3, 40);
    let steps = run_to_idle(&mut small, 16.0, Some(40));
    assert_eq!(steps.iter().sum::<i32>(), 0);
    assert!(!small.is_active());
}

#[test]
fn persistence_round_trips_in_temp_dir() {
    let tmp = std::env::temp_dir().join(format!("winrust-smooth-test-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    assert!(!load_in(&tmp), "defaults to off when missing");
    set_in(&tmp, true);
    assert!(load_in(&tmp));
    set_in(&tmp, false);
    assert!(!load_in(&tmp));
    let _ = fs::remove_dir_all(&tmp);
}
