use super::*;

/// Whether `pixels` (0xAARRGGBB) carry real alpha: some pixel is not opaque and some pixel is not fully
/// transparent. An all-opaque bitmap and one whose alpha byte is unused (all zero, some Shell providers)
/// are plain copies; anything else (a transparent PNG, whatever its file type or origin) must composite.
pub(super) fn has_alpha(pixels: &[u32]) -> bool {
    pixels.iter().any(|&p| (p >> 24) != 0xFF) && pixels.iter().any(|&p| (p >> 24) != 0)
}

/// The size of a bitmap, `None` when GDI cannot describe it or it exceeds the preview size:
/// pixels are only ever read into a buffer bounded by `SIZE`, anything bigger takes the plain copy.
pub(super) unsafe fn bmp_size(bmp: isize) -> Option<(i32, i32)> {
    unsafe {
        let mut bm: BITMAP = std::mem::zeroed();
        if GetObjectW(bmp as HGDIOBJ, size_of::<BITMAP>() as i32, &mut bm as *mut _ as _) == 0 { return None; }
        let (w, h) = (bm.bmWidth, bm.bmHeight.abs());
        (w > 0 && h > 0 && w <= SIZE && h <= SIZE).then_some((w, h))
    }
}

/// Whether the pixels are straight alpha: some partially transparent pixel has a channel above
/// its alpha. Alpha-0 pixels never count (hidden RGB). No evidence means premultiplied: a
/// uniformly dark straight source is indistinguishable from premultiplied, and that ambiguity
/// is unavoidable; it keeps the premultiplied reading.
/// The hover bitmap comes from one `GetImage` call for one file (see `sh::image_so_far`) and
/// arrives as a bare `HBITMAP`: no encoding metadata travels with it, and the `SIIGBF` flags
/// say nothing about alpha encoding. So one encoding is assumed for the whole image. A truly
/// mixed bitmap (straight edges over premultiplied interior, as the desktop canvas composite
/// can produce) is indistinguishable here from a straight gradient: evidence from one pixel
/// scales the rest, which rescues straight gradients and would rescale genuinely
/// premultiplied pixels in such a mix. Both readings cannot be satisfied from the same bytes.
pub(super) fn is_straight(pixels: &[u32]) -> bool {
    pixels.iter().any(|&p| {
        let a = p >> 24;
        a > 0 && a < 255 && (((p >> 16) & 255) > a || ((p >> 8) & 255) > a || (p & 255) > a)
    })
}

/// One pixel made premultiplied under the bitmap-wide `straight` decision: in straight mode
/// every channel scales by its alpha; otherwise channels are already premultiplied and stay.
/// Alpha 0 always hides its RGB.
pub(super) fn to_premult(pixel: u32, straight: bool) -> u32 {
    let [a, r, g, b] = pixel.to_be_bytes();
    if a == 0 { return 0; }
    if !straight { return pixel; }
    let s = |c: u8| ((c as u16 * a as u16 + 127) / 255) as u8;
    u32::from_be_bytes([a, s(r), s(g), s(b)])
}

/// The plain copy: the pre-#4557 paint, and the fallback for every failure below. Releases its DC.
pub(super) unsafe fn copy_bmp(dc: HDC, bmp: isize, w: i32, h: i32) {
    let mem = CreateCompatibleDC(dc);
    if mem.is_null() { return; }
    let old = SelectObject(mem, bmp as HGDIOBJ);
    BitBlt(dc, 0, 0, w, h, mem, 0, 0, SRCCOPY);
    SelectObject(mem, old);
    DeleteDC(mem);
}

/// Paints the preview bitmap `bmp` into `dc` in a `w` x `h` rect over background colour `bg` (COLORREF).
/// Shell pixels can be premultiplied or straight alpha (the reporter's smoke is one grey at every
/// coverage: straight), so the encoding is decided once per bitmap (`is_straight`: any
/// partial pixel with a channel above its alpha), every partial pixel is made premultiplied
/// the same way, composited over `bg`
/// in a buffer bounded by `SIZE` and blitted with `SetDIBitsToDevice`; `SRCCOPY` alone showed
/// transparent pixels black (#4557). Pixels are read before the bitmap is selected anywhere.
/// All-opaque and all-zero-alpha bitmaps (`has_alpha` false) and every failure take the plain copy,
/// so their RGB (including hidden RGB under an unused alpha byte) is never altered.
pub(super) unsafe fn paint_preview(dc: HDC, bmp: isize, w: i32, h: i32, bg: u32) {
    if bmp == 0 || dc.is_null() || w <= 0 || h <= 0 { return; }
    let size = unsafe { bmp_size(bmp) };
    let Some((sw, sh)) = size else { unsafe { copy_bmp(dc, bmp, w, h) }; return; };
    let mut bi: BITMAPINFO = unsafe { std::mem::zeroed() };
    bi.bmiHeader = BITMAPINFOHEADER {
        biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: sw, biHeight: -sh,
        biPlanes: 1, biBitCount: 32, biCompression: BI_RGB, ..unsafe { std::mem::zeroed() }
    };
    let mut px = vec![0u32; (sw as usize) * (sh as usize)];
    let scr = unsafe { GetDC(ptr::null_mut()) };
    let got = unsafe { GetDIBits(scr, bmp as HGDIOBJ, 0, sh as u32, px.as_mut_ptr() as *mut _, &mut bi, DIB_RGB_COLORS) };
    unsafe { ReleaseDC(ptr::null_mut(), scr); }
    if got != sh || !has_alpha(&px) { unsafe { copy_bmp(dc, bmp, w, h) }; return; }
    let (br, bgc, bb) = (bg & 255, (bg >> 8) & 255, (bg >> 16) & 255);
    let straight = is_straight(&px);
    for p in &mut px {
        let q = to_premult(*p, straight);
        let a = (q >> 24) & 255;
        let over = |c: u32, b: u32| (c + (b * (255 - a) + 127) / 255).min(255);
        *p = 0xFF00_0000 | (over((q >> 16) & 255, br) << 16) | (over((q >> 8) & 255, bgc) << 8) | over(q & 255, bb);
    }
    let (dw, dh) = (w.min(sw), h.min(sh));
    let painted = unsafe { SetDIBitsToDevice(dc, 0, 0, dw as u32, dh as u32, 0, 0, 0, dh as u32, px.as_ptr() as *const _, &bi, DIB_RGB_COLORS) };
    if painted != dh { unsafe { copy_bmp(dc, bmp, w, h) }; }
}
