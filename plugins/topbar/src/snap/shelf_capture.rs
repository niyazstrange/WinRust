//! Native Win32 GDI primary-monitor capture and clipboard copy for the
//! floating Screenshot Shelf (clean-room MIT / Apache-2.0, zero new crates).

use super::shelf_store::{self, debug_log};
use std::mem::{size_of, zeroed};
use std::path::PathBuf;
use std::ptr::null_mut;
use windows_sys::Win32::{
    Foundation::{GetLastError, GlobalFree, HWND},
    Graphics::Gdi::*,
    System::{
        DataExchange::{CloseClipboard, EmptyClipboard, SetClipboardData},
        Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock},
    },
    UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN},
};

const CF_DIB: u32 = 8;

pub(super) struct Captured {
    pub(super) dib: Vec<u8>,
    pub(super) w: i32,
    pub(super) h: i32,
    pub(super) path: PathBuf,
    pub(super) filename: String,
}

/// Captures the primary monitor via `BitBlt` + `GetDIBits` (32-bpp `BI_RGB` DIB),
/// writes an atomic BMP file to `%LOCALAPPDATA%\WinRust\screenshots\`, and prunes
/// expired unpinned temp captures.
pub(super) unsafe fn capture_primary(pinned_name: Option<&str>) -> Option<Captured> {
    let w = GetSystemMetrics(SM_CXSCREEN);
    let h = GetSystemMetrics(SM_CYSCREEN);
    if w <= 0 || h <= 0 {
        debug_log(&format!("capture invalid_dims w={w} h={h}"));
        return None;
    }
    let sdc = GetDC(null_mut());
    if sdc.is_null() {
        debug_log(&format!("capture GetDC failed err={}", GetLastError()));
        return None;
    }
    let mdc = CreateCompatibleDC(sdc);
    if mdc.is_null() {
        debug_log(&format!("capture CreateCompatibleDC failed err={}", GetLastError()));
        ReleaseDC(null_mut(), sdc);
        return None;
    }
    let bmp = CreateCompatibleBitmap(sdc, w, h);
    if bmp.is_null() {
        debug_log(&format!("capture CreateCompatibleBitmap failed err={}", GetLastError()));
        DeleteDC(mdc);
        ReleaseDC(null_mut(), sdc);
        return None;
    }
    let old = SelectObject(mdc, bmp as _);
    let blt_ok = BitBlt(mdc, 0, 0, w, h, sdc, 0, 0, SRCCOPY | CAPTUREBLT) != 0;
    if !blt_ok {
        debug_log(&format!("capture BitBlt failed err={}", GetLastError()));
        SelectObject(mdc, old);
        DeleteObject(bmp as _);
        DeleteDC(mdc);
        ReleaseDC(null_mut(), sdc);
        return None;
    }
    let mut bi: BITMAPINFO = zeroed();
    bi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
    bi.bmiHeader.biWidth = w;
    bi.bmiHeader.biHeight = h; // bottom-up DIB: standard CF_DIB and BMP layout
    bi.bmiHeader.biPlanes = 1;
    bi.bmiHeader.biBitCount = 32;
    bi.bmiHeader.biCompression = BI_RGB;
    let pixel_bytes = (w as usize).checked_mul(h as usize).and_then(|n| n.checked_mul(4))?;
    let hdr_bytes = size_of::<BITMAPINFOHEADER>();
    let mut dib = vec![0u8; hdr_bytes + pixel_bytes];
    dib[..hdr_bytes].copy_from_slice(std::slice::from_raw_parts((&bi.bmiHeader as *const BITMAPINFOHEADER).cast::<u8>(), hdr_bytes));
    SelectObject(mdc, old); // GetDIBits requires the bitmap not to be selected into a DC
    let lines = GetDIBits(mdc, bmp, 0, h as u32, dib[hdr_bytes..].as_mut_ptr().cast(), &mut bi, DIB_RGB_COLORS);
    DeleteObject(bmp as _);
    DeleteDC(mdc);
    ReleaseDC(null_mut(), sdc);
    if lines == 0 {
        debug_log(&format!("capture GetDIBits failed err={}", GetLastError()));
        return None;
    }
    let bmp_file = shelf_store::encode_bmp_file(&dib)?;
    let dir = shelf_store::cache_dir()?;
    let filename = shelf_store::next_filename();
    let path = dir.join(&filename);
    if let Err(e) = shelf_store::write_atomic(&path, &bmp_file) {
        debug_log(&format!("capture save failed err={e}"));
        return None;
    }
    let pruned = shelf_store::prune_dir(&dir, pinned_name);
    debug_log(&format!("capture ok w={w} h={h} bytes={} pruned={pruned}", bmp_file.len()));
    Some(Captured { dib, w, h, path, filename })
}

/// Copies a `CF_DIB` buffer to the Windows clipboard (so Visual Clipboard picks it up too).
pub(super) unsafe fn copy_dib_to_clipboard(owner: HWND, dib: &[u8]) -> bool {
    if dib.len() < 40 || !crate::hist::open_clipboard(owner) {
        debug_log("clipboard copy open_failed");
        return false;
    }
    let g = GlobalAlloc(GMEM_MOVEABLE, dib.len());
    if g.is_null() {
        CloseClipboard();
        debug_log(&format!("clipboard copy GlobalAlloc failed err={}", GetLastError()));
        return false;
    }
    let p = GlobalLock(g) as *mut u8;
    if p.is_null() {
        GlobalFree(g);
        CloseClipboard();
        debug_log(&format!("clipboard copy GlobalLock failed err={}", GetLastError()));
        return false;
    }
    std::ptr::copy_nonoverlapping(dib.as_ptr(), p, dib.len());
    GlobalUnlock(g);
    EmptyClipboard();
    let ok = !SetClipboardData(CF_DIB, g).is_null();
    if !ok {
        let err = GetLastError();
        GlobalFree(g);
        debug_log(&format!("clipboard copy SetClipboardData failed err={err}"));
    } else {
        debug_log(&format!("clipboard copy ok bytes={}", dib.len()));
    }
    CloseClipboard();
    ok
}
