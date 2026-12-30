use super::*;

#[test]
fn transparency_is_opt_in_and_never_hides_the_window() {
    assert_eq!(window_alpha(false, 35), 255);
    assert_eq!(window_alpha(true, 0), 255);
    assert_eq!(window_alpha(true, 20), 204);
    assert_eq!(window_alpha(true, 35), 165);
    assert_eq!(window_alpha(true, 255), 165);
}

#[test]
fn the_content_column_stays_beside_the_sidebar_at_every_scale() {
    for dpi in [96, 120, 144, 192] {
        for w in [680, 940, 1010, 2200] {
            let (l, r) = col(w * dpi / 96, dpi);
            assert!(l >= SIDE * dpi / 96 && r <= w * dpi / 96 && r > l && r - l <= COL_MAX * dpi / 96);
            let (tl, tr) = track(w * dpi / 96, dpi);
            assert!(l < tl && tl < tr && tr < r);
        }
    }
}

#[test]
fn theme_switches_between_aurora_and_solid_background() {
    use winrust_common::style::{ALL, PALS, Style};
    let pal = |s: Style| &PALS[ALL.iter().position(|&v| v == s).unwrap()];
    let norm = pal(Style::Normal);
    let card_dark = mix(norm.bg, norm.text, 0.06);

    let aurora = theme_for(norm, Style::Normal, None, true, card_dark);
    assert!(aurora.glass);
    assert_eq!(aurora.bg, rgb(34, 40, 58));

    let solid = theme_for(norm, Style::Normal, None, false, card_dark);
    assert!(!solid.glass);
    assert_eq!(solid.bg, rgb(22, 22, 24));
    assert_eq!(solid.card, card_dark);

    let custom = rgb(16, 32, 48);
    let solid_custom = theme_for(norm, Style::Normal, Some(custom), false, mix(custom, norm.text, 0.06));
    assert!(!solid_custom.glass);
    assert_eq!(solid_custom.bg, custom);

    let light = theme_for(pal(Style::Win11Light), Style::Win11Light, None, false, rgb(255, 255, 255));
    assert!(!light.glass && light.light);
    assert_eq!(light.bg, rgb(243, 243, 243));
    assert_eq!(light.card, rgb(255, 255, 255));
}
