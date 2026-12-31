use super::*;

/// Paints a dock: its glass, then `content` over it.
pub(super) unsafe fn glass_bar(hwnd: HWND, content: impl FnOnce(HDC, RECT, [HFONT; 4])) {
    let mut ps: PAINTSTRUCT = zeroed();
    let wdc = BeginPaint(hwnd, &mut ps);
    let mut cr: RECT = zeroed();
    GetClientRect(hwnd, &mut cr);
    let (w, h) = (cr.right, cr.bottom);
    let (dc, bits) = if w > 1 && h > 1 {
        FRAMES.with_borrow_mut(|frames| {
            let slot = frames.entry(hwnd).or_insert_with(|| Cell::new(FrameBuf::EMPTY));
            frame_buffer(slot, wdc, w, h, true)
        })
    } else {
        (null_mut(), null_mut())
    };
    if !dc.is_null() && !bits.is_null() {
        std::slice::from_raw_parts_mut(bits, (w * h) as usize).fill(0);
        let _frame = liquid::frame(dc, bits, w, h);
        liquid::home(super::super::dock_anim::home_pos(hwnd));
        liquid::base(hwnd, bits, w, h, mac::radius(h), liquid::Mat::Bar, true);
        liquid::home(None);
        SetBkMode(dc, TRANSPARENT as i32);
        let fonts = bar_fonts();
        let of = SelectObject(dc, fonts[0]);
        content(dc, cr, fonts);
        liquid::present(hwnd, dc, bits, w, h);
        SelectObject(dc, of);
        super::super::dock_anim::note_painted(hwnd);
    }
    EndPaint(hwnd, &ps);
}
