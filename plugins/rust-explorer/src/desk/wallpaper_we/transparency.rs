use super::*;

/// Keeps top-level Wallpaper Engine anchors click-through, layered, and non-activating so they never turn into
/// an opaque black sheet or absorb desktop clicks during logon or style churn.
pub(in super::super) fn enforce_wpe_anchor_exstyle(ex: u32) -> u32 {
    ex | WPE_ANCHOR_EX
}

pub(in super::super) fn wpe_anchor_missing_exstyle(ex: u32) -> bool {
    ex & WPE_ANCHOR_EX != WPE_ANCHOR_EX
}

/// Immediately restores a top-level anchor's alpha-0 ULW surface after an external style change (`WM_STYLECHANGED`),
/// guarded against re-entrancy from our own `SetWindowLongW` calls inside `paint_wpe_transparent`.
pub(in super::super) unsafe fn repair_wpe_anchor_if_needed(hwnd: HWND) {
    if WPE_REPAIRING.get() || hwnd.is_null() || IsWindow(hwnd) == 0 || !GetParent(hwnd).is_null() {
        return;
    }
    if needs_wpe_transparent(hwnd) {
        WPE_REPAIRING.set(true);
        let _ = paint_wpe_transparent(hwnd);
        WPE_REPAIRING.set(false);
    }
}

/// Give an anchor a ULW surface made of pure alpha-0 pixels (not just LWA_ALPHA constant alpha). WE's attach code and
/// window style churn can clear SetLayeredWindowAttributes flags, which turns a plain layered window into an opaque black
/// sheet; a ULW alpha-0 surface stays invisible unless someone replaces the ULW surface itself.
pub(super) unsafe fn paint_wpe_transparent(hwnd: HWND) -> bool {
    if hwnd.is_null() || IsWindow(hwnd) == 0 { return false; }
    let ex = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
    let has_lwa = GetLayeredWindowAttributes(hwnd, ptr::null_mut(), ptr::null_mut(), ptr::null_mut()) != 0;
    let want_ex = enforce_wpe_anchor_exstyle(ex);
    if has_lwa {
        // Per Win32 docs, UpdateLayeredWindow fails after SetLayeredWindowAttributes until WS_EX_LAYERED is toggled off and back on.
        WPE_TOGGLING_LAYERED.set(true);
        SetWindowLongW(hwnd, GWL_EXSTYLE, (want_ex & !WS_EX_LAYERED) as i32);
        WPE_TOGGLING_LAYERED.set(false);
    }
    if has_lwa || ex != want_ex {
        SetWindowLongW(hwnd, GWL_EXSTYLE, want_ex as i32);
        SetWindowPos(hwnd, ptr::null_mut(), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED);
    }
    let mut r: RECT = std::mem::zeroed();
    GetWindowRect(hwnd, &mut r);
    let w = (r.right - r.left).max(MIN_WPE_W);
    let h = (r.bottom - r.top).max(MIN_WPE_H);
    let scr = GetDC(ptr::null_mut());
    let dc = CreateCompatibleDC(scr);
    let mut bits: *mut core::ffi::c_void = ptr::null_mut();
    let mut bi: BITMAPINFO = std::mem::zeroed();
    bi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
    bi.bmiHeader.biWidth = w;
    bi.bmiHeader.biHeight = -h; // top-down
    bi.bmiHeader.biPlanes = 1;
    bi.bmiHeader.biBitCount = 32;
    bi.bmiHeader.biCompression = BI_RGB;
    let bmp = CreateDIBSection(dc, &bi, DIB_RGB_COLORS, &mut bits, ptr::null_mut(), 0);
    let mut ok = false;
    if !bmp.is_null() {
        if !bits.is_null() { ptr::write_bytes(bits as *mut u8, 0, (w as usize) * (h as usize) * 4); }
        let old = SelectObject(dc, bmp as _);
        let dst = POINT { x: r.left, y: r.top };
        let sz = windows_sys::Win32::Foundation::SIZE { cx: w, cy: h };
        let src = POINT { x: 0, y: 0 };
        let bf = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
        ok = UpdateLayeredWindow(hwnd, scr, &dst, &sz, dc, &src, 0, &bf, ULW_ALPHA) != 0;
        SelectObject(dc, old);
        DeleteObject(bmp as _);
    }
    DeleteDC(dc);
    ReleaseDC(ptr::null_mut(), scr);
    ok
}

/// True when an anchor lost its ULW alpha-0 surface or click-through style (WS_EX_LAYERED / WS_EX_TRANSPARENT /
/// WS_EX_NOACTIVATE cleared, switched to LWA_ALPHA, moved, or resized).
pub(super) unsafe fn needs_wpe_transparent(hwnd: HWND) -> bool {
    if hwnd.is_null() || IsWindow(hwnd) == 0 { return false; }
    let ex = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
    if wpe_anchor_missing_exstyle(ex) { return true; }
    // GetLayeredWindowAttributes succeeds only when SetLayeredWindowAttributes was used instead of ULW.
    if GetLayeredWindowAttributes(hwnd, ptr::null_mut(), ptr::null_mut(), ptr::null_mut()) != 0 { return true; }
    let mut r: RECT = std::mem::zeroed();
    GetWindowRect(hwnd, &mut r);
    let cur = (r.left, r.top, (r.right - r.left).max(MIN_WPE_W), (r.bottom - r.top).max(MIN_WPE_H));
    WPE_PAINTED_RECT.get() != Some(cur)
}
