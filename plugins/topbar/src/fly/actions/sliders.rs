use super::*;

pub(in super::super) fn slide_pick(k: Kind, mac: bool, a: Act, last: i32, x: i32, rect: RECT) -> (i32, Option<i32>) {
    let span = slider_span(k, mac, rect);
    if a == Act::VolSlide { crate::slider::volume_at(last, x, span) } else { crate::slider::brightness_at(last, x, span) }
}

pub(in super::super) fn set_strength(v: i32, dragging: bool) -> bool {
    use winrust_common::night_light;
    if !night_light::set_level(v as u32, dragging) {
        quick_changed();
        return false;
    }
    QUICK_READ.with_borrow_mut(ReadSlot::invalidate);
    let mut state = QUICK_CACHE.get();
    let old = state.night_k;
    state.night_k = night_light::temperature();
    QUICK_CACHE.set(state);
    if old != state.night_k { night_light::notify_settings(); }
    old != state.night_k
}

pub(in super::super) fn night_span(rect: RECT) -> crate::slider::Span {
    crate::slider::Span::track(rect.left, rect.right, sc(10), sc(10))
}

pub(in super::super) fn night_at(x: i32, rect: RECT) -> i32 {
    crate::slider::volume_at(-1, x, night_span(rect)).0
}

pub(in super::super) unsafe fn slide(k: Kind, a: Act, x: i32, rect: RECT) -> bool {
    if a == Act::NightSlide {
        return set_strength(night_at(x, rect), true);
    }
    let last = if a == Act::VolSlide { crate::slider::shown_volume(VOL.get()) } else { BRIGHT.get() };
    let (v, write) = slide_pick(k, crate::mac(), a, last, x, rect);
    if a == Act::VolSlide {
        if let Some(v) = write { set_volume(v); return true; }
        return false;
    }
    BRIGHT.set(v);
    if let Some(v) = write {
        // brightness writes each level the pointer passes, not only on release (#558)
        displays::set_all(v);
        return true;
    }
    false
}
