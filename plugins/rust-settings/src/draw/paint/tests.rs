use super::*;

#[test]
fn art_reaches_the_client_edge_without_stretching_or_covering_the_caption() {
    for dpi in [96, 110, 120, 144, 168, 192, 240] {
        for cw in [680, 800, 1024, 1153, 1400, 1920, 3440].map(|w| w * dpi / 96) {
            let (l, r) = col(cw, dpi);
            let title = 220 * dpi / 96;
            let art = landscape(cw, dpi, l, r, title).unwrap();
            assert_eq!(art.right, cw);
            assert_eq!(art.bottom, HEAD * dpi / 96 - 1);
            assert!(art.top >= 37 * dpi / 96);
            let error = (art.right - art.left) * 44 - (art.bottom - art.top) * 120;
            assert!(error.abs() <= 60); // at most half a device pixel in height
            assert!(art.left >= l + title + 16 * dpi / 96);
            assert!(landscape(cw, dpi, l, r, r - l).is_none());
        }
    }
}

#[test]
fn narrow_header_keeps_the_back_button_and_translated_title_first() {
    for dpi in [96, 120, 144, 192, 240] {
        let p = |v: i32| v * dpi / 96;
        let cw = p(680);
        let (l, r) = col(cw, dpi);
        let limit = r - l - p(16) - p(120);
        assert!(landscape(cw, dpi, l, r, limit).is_some());
        assert!(landscape(cw, dpi, l, r, limit + 1).is_none());
        assert!(landscape(cw, dpi, back_rect(cw, dpi).right + p(12), r, p(220)).is_none());
    }
}

#[test]
fn scroll_damage_excludes_stationary_chrome_and_stops_on_a_wider_update() {
    for (w, h, dpi) in [(1050, 756, 96), (1920, 1080, 96), (3840, 2160, 144)] {
        let rc = RECT { right: w, bottom: h, ..RECT::default() };
        let b = ScrollArea::new(w, h, dpi).unwrap();
        let (left, right) = col(w, dpi);
        assert!(b.rows.left > SIDE * dpi / 96 && b.rows.left < left && b.rows.right > right);
        assert_eq!((b.damage.top, b.damage.right, b.damage.bottom), (HEAD * dpi / 96, w, h));
        assert!(b.matches(rc, b.damage));
        assert!(!b.matches(rc, rc));
        assert!(!b.matches(RECT { bottom: h + 1, ..rc }, b.damage));
        SCROLL.set(Some(b));
        stale();
        assert!(SCROLL.get().is_none());
    }
}

#[test]
fn sidebar_needs_a_matching_frame_and_no_page_damage() {
    let rc = RECT { left: 0, top: 0, right: 1280, bottom: 900 };
    let side = RECT { right: SIDE * 144 / 96, ..rc };
    let still = Some((1280, 900, 144));
    assert!(sidebar_only(side, rc, 144, still));
    assert!(!sidebar_only(rc, rc, 144, still));
    assert!(!sidebar_only(RECT { right: side.right + 1, ..side }, rc, 144, still));
    assert!(!sidebar_only(side, RECT { right: 1400, ..rc }, 144, still));
    assert!(!sidebar_only(side, rc, 120, still));
    STILL.set(still);
    stale();
    assert!(!sidebar_only(side, rc, 144, STILL.get()));
}

#[test]
fn prompts_countdowns_and_live_clocks_keep_the_full_paint_path() {
    let mut a = App { page: TOPBAR_PAGE, ..App::default() };
    a.pages.resize_with(TOPBAR_PAGE + 1, || Page { title: String::new(), rows: Vec::new() });
    for kind in [0, 1] {
        a.pages[TOPBAR_PAGE].rows = vec![Row::BarPreview(kind, 0), Row::BarPreview(kind, 1)];
        assert!(!can_reuse(&a));
    }
    a.home = true;
    assert!(can_reuse(&a));
    a.prompt = Some(Prompt::Ssid);
    assert!(!can_reuse(&a));
    a.prompt = None;
    a.pending = 1;
    assert!(!can_reuse(&a));
    a.pending = 0;
    a.thumb = Some(0);
    assert!(!can_reuse(&a));
}
