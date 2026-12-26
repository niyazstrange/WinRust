//! Painting and button layout for the floating Screenshot Shelf overlay card.

use super::shelf::{Btn, STATE};
use std::mem::{size_of, zeroed};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    UI::WindowsAndMessaging::GetClientRect,
};

pub(super) fn btn_rects(w: i32, h: i32) -> (RECT, RECT, RECT, RECT) {
    let pad = crate::sc(12);
    let bh = crate::sc(28);
    let by = h - pad - bh;
    let gap = crate::sc(6);
    let bw = ((w - pad * 2 - gap * 2) / 3).max(40);
    let close = RECT { left: w - pad - crate::sc(24), top: crate::sc(8), right: w - pad, bottom: crate::sc(32) };
    let copy = RECT { left: pad, top: by, right: pad + bw, bottom: by + bh };
    let save = RECT { left: copy.right + gap, top: by, right: copy.right + gap + bw, bottom: by + bh };
    let pin = RECT { left: save.right + gap, top: by, right: w - pad, bottom: by + bh };
    (close, copy, save, pin)
}

pub(super) fn hit_btn(w: i32, h: i32, x: i32, y: i32) -> Option<Btn> {
    let (close, copy, save, pin) = btn_rects(w, h);
    let inside = |r: RECT| x >= r.left && x < r.right && y >= r.top && y < r.bottom;
    if inside(close) { Some(Btn::Close) }
    else if inside(copy) { Some(Btn::Copy) }
    else if inside(save) { Some(Btn::Save) }
    else if inside(pin) { Some(Btn::Pin) }
    else { None }
}

unsafe fn mk_font(px: i32, weight: i32, face: &str) -> HFONT {
    let mut lf: LOGFONTW = zeroed();
    lf.lfHeight = -crate::sc(px);
    lf.lfWeight = weight;
    lf.lfQuality = CLEARTYPE_QUALITY;
    for (d, s) in lf.lfFaceName.iter_mut().zip(face.encode_utf16()) { *d = s; }
    CreateFontIndirectW(&lf)
}

pub(super) unsafe fn paint(hw: HWND) {
    let mut ps: PAINTSTRUCT = zeroed();
    let wdc = BeginPaint(hw, &mut ps);
    let mut cr: RECT = zeroed();
    GetClientRect(hw, &mut cr);
    let (w, h) = (cr.right.max(1), cr.bottom.max(1));
    let dc = CreateCompatibleDC(wdc);
    let bmp = CreateCompatibleBitmap(wdc, w, h);
    let old = SelectObject(dc, bmp as _);
    SetBkMode(dc, TRANSPARENT as i32);
    winrust_common::dwrite::begin_text_frame(dc, w, h);
    let p = crate::pal();
    let card_bg = winrust_common::style::card();
    crate::fill(dc, cr, p.line, 0);
    crate::fill(dc, RECT { left: 1, top: 1, right: (w - 1).max(1), bottom: (h - 1).max(1) }, p.bg, 0);
    let (close_r, copy_r, save_r, pin_r) = btn_rects(w, h);
    let f_title = mk_font(12, FW_SEMIBOLD as i32, winrust_common::style::ui_face());
    let f_small = mk_font(11, FW_NORMAL as i32, winrust_common::style::ui_face());
    let f_ico = mk_font(12, FW_NORMAL as i32, winrust_common::style::icon_face());
    STATE.with_borrow(|s| {
        let Some(st) = s.as_ref() else { return };
        SelectObject(dc, f_title as _);
        let title = match st.status {
            Some((msg, _)) => msg.to_string(),
            None if st.pinned => format!("{} · {}×{}", winrust_common::t!("Снимок", "Screenshot", tw: "螢幕截圖"), st.cap.w, st.cap.h),
            None => format!("{}×{} · {}s", st.cap.w, st.cap.h, st.remaining_ms.div_ceil(1000)),
        };
        crate::text(dc, &title, RECT { left: crate::sc(12), top: crate::sc(8), right: close_r.left - crate::sc(6), bottom: crate::sc(32) }, p.text, DT_LEFT);
        if st.hot == Some(Btn::Close) { crate::fill(dc, close_r, crate::mix(p.bg, p.text, 0.12), crate::sc(6)); }
        SelectObject(dc, f_ico as _);
        crate::text(dc, "\u{E711}", close_r, if st.hot == Some(Btn::Close) { p.text } else { p.dim }, DT_CENTER);
        let pr = RECT { left: crate::sc(12), top: crate::sc(38), right: w - crate::sc(12), bottom: copy_r.top - crate::sc(10) };
        crate::fill(dc, pr, card_bg, crate::sc(6));
        let (pw, ph) = ((pr.right - pr.left - 4).max(1), (pr.bottom - pr.top - 4).max(1));
        let scale = (pw as f32 / st.cap.w.max(1) as f32).min(ph as f32 / st.cap.h.max(1) as f32);
        let (dw, dh) = (((st.cap.w as f32 * scale) as i32).max(1), ((st.cap.h as f32 * scale) as i32).max(1));
        let (dx, dy) = (pr.left + (pr.right - pr.left - dw) / 2, pr.top + (pr.bottom - pr.top - dh) / 2);
        if st.cap.dib.len() > size_of::<BITMAPINFOHEADER>() {
            SetStretchBltMode(dc, HALFTONE);
            let hdr = st.cap.dib.as_ptr() as *const BITMAPINFO;
            let px = st.cap.dib[size_of::<BITMAPINFOHEADER>()..].as_ptr().cast();
            StretchDIBits(dc, dx, dy, dw, dh, 0, 0, st.cap.w, st.cap.h, px, hdr, DIB_RGB_COLORS, SRCCOPY);
        }
        SelectObject(dc, f_small as _);
        let pin_lbl = if st.pinned { winrust_common::t!("Закреп (P)", "Pinned (P)", tw: "已釘選 (P)") } else { winrust_common::t!("Закрепить (P)", "Pin (P)", tw: "釘選 (P)") };
        for (btn, r, lbl, active) in [
            (Btn::Copy, copy_r, winrust_common::t!("Копия (C)", "Copy (C)", tw: "複製 (C)"), false),
            (Btn::Save, save_r, winrust_common::t!("Файл (S)", "Save (S)", tw: "儲存 (S)"), false),
            (Btn::Pin, pin_r, pin_lbl, st.pinned),
        ] {
            let hot = st.hot == Some(btn);
            let bg = if active { crate::mix(card_bg, p.accent, if hot { 0.34 } else { 0.22 }) } else if hot { crate::mix(card_bg, p.text, 0.10) } else { card_bg };
            crate::fill(dc, r, bg, crate::sc(6));
            crate::text(dc, lbl, r, if active { p.accent } else { p.text }, DT_CENTER);
        }
    });
    winrust_common::dwrite::finish_text_frame();
    BitBlt(wdc, 0, 0, w, h, dc, 0, 0, SRCCOPY);
    for f in [f_title, f_small, f_ico] { DeleteObject(f as _); }
    SelectObject(dc, old);
    DeleteObject(bmp as _);
    DeleteDC(dc);
    EndPaint(hw, &ps);
}
