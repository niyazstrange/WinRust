use super::*;

#[test]
fn bar_slide_tracks_wall_clock_without_frame_cap_or_reset() {
    let slide = BarSlide { t0: 1000, p0: 0.0, target: 1.0, show_ms: 380.0, hide_ms: 240.0, last_pos: None };
    // A 150 ms DWM stall jumps to the real elapsed ratio rather than clamping dt to 50 ms.
    assert!((slide.progress(1190) - 0.5).abs() < 0.01);
    assert_eq!(slide.progress(1380), 1.0);
    // Re-triggering toward the same target while in flight must not reset t0.
    assert!(!should_start_slide(Some(slide), 0.5, 1.0));
    // Reversing mid-slide restarts from the current progress with proportional remaining duration.
    assert!(should_start_slide(Some(slide), 0.5, 0.0));
    let rev = BarSlide { t0: 2000, p0: 0.5, target: 0.0, show_ms: 380.0, hide_ms: 240.0, last_pos: None };
    assert!((rev.progress(2060) - 0.25).abs() < 0.01);
    assert_eq!(rev.progress(2120), 0.0);
    let dock = BarSlide { t0: 1000, p0: 0.0, target: 1.0, show_ms: 200.0, hide_ms: 150.0, last_pos: None };
    assert!((dock.progress(1100) - 0.5).abs() < 0.01);
    assert_eq!(dock.progress(1200), 1.0);
    let dock_out = BarSlide { t0: 2000, p0: 1.0, target: 0.0, show_ms: 200.0, hide_ms: 150.0, last_pos: None };
    assert!((dock_out.progress(2075) - 0.5).abs() < 0.01);
    assert_eq!(dock_out.progress(2150), 0.0);
}

#[test]
fn now_ms_is_monotonic_and_non_zero() {
    let a = unsafe { now_ms() };
    let b = unsafe { now_ms() };
    assert!(a >= CLOCK_BASE_MS);
    assert!(b >= a);
}

#[test]
fn slide_speed_parses_known_values_and_normalizes_unknown_to_normal() {
    use SlideSpeed::*;
    assert_eq!(SlideSpeed::from_opt(0), Normal);
    assert_eq!(SlideSpeed::from_opt(1), Fast);
    assert_eq!(SlideSpeed::from_opt(2), Off);
    assert_eq!(SlideSpeed::from_opt(3), Normal);
    assert_eq!(SlideSpeed::from_opt(u32::MAX), Normal);
    assert_eq!([Normal as u32, Fast as u32, Off as u32], [0, 1, 2]);
    assert_eq!(OPTS[Opt::HideSlide as usize].1, "topbar-hide-slide.txt");
}

#[test]
fn slide_durations_for_respects_motion_speed_and_dock() {
    use SlideSpeed::*;
    assert_eq!(slide_durations_for(true, Normal, false), (BAR_SHOW_MS, BAR_HIDE_MS));
    assert_eq!(slide_durations_for(true, Normal, true), (DOCK_SHOW_MS, DOCK_HIDE_MS));
    let (bf_in, bf_out) = slide_durations_for(true, Fast, false);
    assert!(bf_in > 1.0 && bf_in < BAR_SHOW_MS && bf_out > 1.0 && bf_out < BAR_HIDE_MS);
    let (df_in, df_out) = slide_durations_for(true, Fast, true);
    assert!(df_in > 1.0 && df_in < DOCK_SHOW_MS && df_out > 1.0 && df_out < DOCK_HIDE_MS);
    assert_eq!(slide_durations_for(true, Off, false), (1.0, 1.0));
    assert_eq!(slide_durations_for(true, Off, true), (1.0, 1.0));
    for speed in [Normal, Fast, Off] {
        for dock in [false, true] {
            assert_eq!(slide_durations_for(false, speed, dock), (1.0, 1.0));
        }
    }
}
