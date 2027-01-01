use super::*;

pub(super) unsafe fn rrect_path(r: RectF, rad: f32) -> *mut GpPath {
    let (x, y, w, h) = (r.left, r.top, r.w(), r.h());
    let d = rad.min(w).min(h);
    let mut path: *mut GpPath = null_mut();
    GdipCreatePath(FillModeAlternate, &mut path);
    GdipAddPathArc(path, x, y, d, d, 180.0, 90.0);
    GdipAddPathArc(path, x + w - d, y, d, d, 270.0, 90.0);
    GdipAddPathArc(path, x + w - d, y + h - d, d, d, 0.0, 90.0);
    GdipAddPathArc(path, x, y + h - d, d, d, 90.0, 90.0);
    GdipClosePathFigure(path);
    path
}

pub(in super::super) unsafe fn draw_rrect_f(dc: HDC, r: RectF, fill_col: u32, border_col: Option<u32>, rad: f32) {
    let (w, h) = (r.w(), r.h());
    if w <= 0.0 || h <= 0.0 { return; }
    let rad = if crate::style().square() { 0.0 } else { rad };
    let mut g: *mut GpGraphics = null_mut();
    if rad <= 0.0 || GdipCreateFromHDC(dc, &mut g) != 0 || g.is_null() {
        let br = CreateSolidBrush(fill_col);
        let wr = RECT { left: r.left.round() as i32, top: r.top.round() as i32, right: r.right.round() as i32, bottom: r.bottom.round() as i32 };
        FillRect(dc, &wr, br);
        DeleteObject(br);
        if let Some(bc) = border_col {
            let edge = CreateSolidBrush(bc);
            FrameRect(dc, &wr, edge);
            DeleteObject(edge);
        }
        return;
    }
    GdipSetSmoothingMode(g, SmoothingModeAntiAlias);
    GdipSetPixelOffsetMode(g, PixelOffsetModeHalf);
    let path = rrect_path(r, rad);
    let mut br: *mut GpSolidFill = null_mut();
    GdipCreateSolidFill(argb(fill_col, 246), &mut br);
    GdipFillPath(g, br as *mut GpBrush, path);
    GdipDeleteBrush(br as *mut GpBrush);
    if let Some(bc) = border_col {
        let mut pen: *mut GpPen = null_mut();
        if GdipCreatePen1(argb(bc, 255), 1.0, UnitPixel, &mut pen) == 0 && !pen.is_null() {
            GdipDrawPath(g, pen, path);
            GdipDeletePen(pen);
        }
    }
    GdipDeletePath(path);
    GdipDeleteGraphics(g);
}
