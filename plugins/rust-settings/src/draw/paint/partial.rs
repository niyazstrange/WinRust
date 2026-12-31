use super::*;

pub(super) unsafe fn paint_sidebar(hwnd: HWND, dc: HDC, rc: RECT, update: RECT) -> bool {
    let dpi = APP.with_borrow(|a| a.dpi);
    if !sidebar_only(update, rc, dpi, STILL.get()) { return false; }
    let Some((bmp, _, _)) = SURFACE.get().filter(|&(b, w, h)| !b.is_null() && (w, h) == (rc.right, rc.bottom)) else { return false };
    unsafe {
        let mem = CreateCompatibleDC(dc);
        if mem.is_null() { return false; }
        let old = SelectObject(mem, bmp);
        if old.is_null() { DeleteDC(mem); return false; }
        // Restrict both the cached backdrop copy and DirectWrite's BindDC.
        let clipped = IntersectClipRect(mem, 0, 0, update.right, update.bottom) > 1;
        if clipped {
            let t = theme();
            glass::backdrop(mem, rc.right, rc.bottom, &t, dpi);
            let searching = !GetDlgItem(hwnd, sidebar::NAV_SEARCH).is_null();
            APP.with_borrow(|a| {
                let mut ink = Ink::new(update, 1.0);
                sidebar::paint(mem, a, &t, rc.bottom, searching, &mut ink);
                ink.flush(mem, update, a);
            });
        }
        let copied = clipped && BitBlt(dc, 0, 0, update.right, update.bottom, mem, 0, 0, SRCCOPY) != 0;
        SelectObject(mem, old);
        DeleteDC(mem);
        copied
    }
}
