use super::*;

pub(super) unsafe fn fill_bg_dirty(surf: &mut Surface, dirty: RECT, live: bool, cutouts: &[RECT]) {
    let (cw, ch) = (surf.w, surf.h);
    let (x0, x1, y0, y1) = (dirty.left.clamp(0, cw), dirty.right.clamp(0, cw), dirty.top.clamp(0, ch), dirty.bottom.clamp(0, ch));
    if x1 <= x0 || y1 <= y0 { return; }
    if live {
        let buf = std::slice::from_raw_parts_mut(surf.bits, (cw * ch) as usize);
        for y in y0..y1 { buf[(y * cw) as usize + x0 as usize..(y * cw) as usize + x1 as usize].fill(0x0100_0000); }
        for cut in cutouts {
            let (cx0, cx1, cy0, cy1) = (cut.left.clamp(x0, x1), cut.right.clamp(x0, x1), cut.top.clamp(y0, y1), cut.bottom.clamp(y0, y1));
            for y in cy0..cy1 { buf[(y * cw) as usize + cx0 as usize..(y * cw) as usize + cx1 as usize].fill(0); }
        }
    } else {
        let (bmp, bw, bh) = WALL.get();
        if bmp != 0 && bw > 0 && bh > 0 {
            struct WallDc(std::cell::Cell<isize>); impl Drop for WallDc { fn drop(&mut self) { let p = self.0.get(); if p != 0 { unsafe { DeleteDC(p as HDC); } } } }
            thread_local! { static WALL_DC: WallDc = const { WallDc(std::cell::Cell::new(0)) }; }
            let (ox, oy) = desk::list_offset();
            if x0 + ox < 0 || y0 + oy < 0 || x1 + ox > bw || y1 + oy > bh {
                let bg = argb(255, GetSysColor(COLOR_BACKGROUND));
                let buf = std::slice::from_raw_parts_mut(surf.bits, (cw * ch) as usize);
                for y in y0..y1 { buf[(y * cw) as usize + x0 as usize..(y * cw) as usize + x1 as usize].fill(bg); }
            }
            let mem = WALL_DC.with(|w| match w.0.get() as HDC { p if !p.is_null() => p, _ => { let p = CreateCompatibleDC(surf.dc); w.0.set(p as isize); p } });
            if !mem.is_null() { let old = SelectObject(mem, bmp as HGDIOBJ); BitBlt(surf.dc, x0, y0, x1 - x0, y1 - y0, mem, x0 + ox, y0 + oy, SRCCOPY); SelectObject(mem, old); }
        } else {
            let bg = argb(255, GetSysColor(COLOR_BACKGROUND));
            let buf = std::slice::from_raw_parts_mut(surf.bits, (cw * ch) as usize);
            for y in y0..y1 { buf[(y * cw) as usize + x0 as usize..(y * cw) as usize + x1 as usize].fill(bg); }
        }
    }
}
