use super::*;

pub fn pal() -> winrust_common::style::Pal {
    use winrust_common::style as st;
    let mut p = *st::pal();
    if matches!(st::style(), st::Style::Win11Light | st::Style::Win11Dark) && st::custom_colors().is_none() {
        p.accent = st::desktop::accent(p.accent);
    }
    p
}

/// `font`, kept for good: for a paint that runs on every frame. Never `DeleteObject` it.
pub(crate) fn kept_font(px: i32, weight: i32, face: &'static str) -> isize {
    thread_local!(static KEPT: RefCell<HashMap<(i32, i32, &'static str), isize>> = RefCell::new(HashMap::new()));
    let height = text_height(sc(px), face); // the few sizes of the look, once per scale the window has been at
    KEPT.with_borrow_mut(|k| *k.entry((height, weight, face)).or_insert_with(|| raw_font(height, weight, face)))
}

pub fn font(px: i32, weight: i32, face: &str) -> isize {
    font_px(sc(px), weight, face)
}

pub(crate) fn font_px(height: i32, weight: i32, face: &str) -> isize {
    raw_font(text_height(height, face), weight, face)
}
fn text_height(height: i32, face: &str) -> i32 {
    if face == winrust_common::style::icon_face() { return height; }
    (height as f32 * winrust_common::style::desktop::text_scale()).round() as i32
}
fn raw_font(height: i32, weight: i32, face: &str) -> isize {
    unsafe { CreateFontW(-height, 0, 0, 0, weight, 0, 0, 0, 1, 0, 0, 5, 0, w(face).as_ptr()) as isize }
}
