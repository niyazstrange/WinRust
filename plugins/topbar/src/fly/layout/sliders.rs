use super::*;

/// Slider row hit-test rect in `Kind::Quick` (`glass` = Oxid style) for `a` at logical row top `y`.
pub(in super::super) fn quick_slider_rect(w: i32, y: i32, glass: bool, _a: Act) -> RECT {
    if glass { r(QM + 38, y, w - QM - 38, y + 40) } else { r(64, y, w - 64, y + 40) }
}

/// Capsule rectangle of an Oxid slider inside its hit-test row `rc`.
pub(in super::super) fn slider_capsule(k: Kind, rc: RECT) -> RECT {
    if k == Kind::Volume {
        RECT { left: rc.left + sc(4), top: rc.top + sc(7), right: rc.right - sc(SL_PCT_W + 4), bottom: rc.bottom - sc(7) }
    } else {
        RECT { left: rc.left, top: rc.top + sc(5), right: rc.right, bottom: rc.bottom - sc(5) }
    }
}

/// Active thumb-center travel span shared by slider drawing and pointer hit mapping.
pub(in super::super) fn slider_span(k: Kind, mac: bool, rc: RECT) -> crate::slider::Span {
    if mac && !matches!(k, Kind::Mixer | Kind::Brightness) { let c = slider_capsule(k, rc); crate::slider::Span::capsule(c.left, c.top, c.right, c.bottom) }
    else { crate::slider::Span::track(rc.left, rc.right, sc(10), sc(10 + SL_PCT_W)) }
}

pub(in super::super) fn night_rects(w: i32) -> (RECT, RECT, RECT, RECT) {
    let hdr = detail_header::detail_header_rects(w, true, false, false);
    let rect = |[l, t, right, b]: [i32; 4]| r(l, t, right, b);
    (rect(hdr.back.unwrap()), rect(hdr.title), rect(hdr.switch), r(18, 90, w - 18, 130))
}
