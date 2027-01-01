use super::*;

pub(super) unsafe fn copy_screen(x: i32, y: i32, w: i32, h: i32) -> Option<HBITMAP> {
    if w <= 0 || h <= 0 {
        return None;
    }
    let scr = GetDC(null_mut());
    if scr.is_null() {
        return None;
    }
    let mem = CreateCompatibleDC(scr);
    let bmp = CreateCompatibleBitmap(scr, w, h);
    if mem.is_null() || bmp.is_null() {
        if !bmp.is_null() {
            DeleteObject(bmp);
        }
        if !mem.is_null() {
            DeleteDC(mem);
        }
        ReleaseDC(null_mut(), scr);
        return None;
    }
    let old = SelectObject(mem, bmp);
    BitBlt(mem, 0, 0, w, h, scr, x, y, SRCCOPY | 0x4000_0000); // CAPTUREBLT: layered windows (the wallpaper, overlays) too
    SelectObject(mem, old);
    DeleteDC(mem);
    ReleaseDC(null_mut(), scr);
    Some(bmp)
}

/// Saves a screen bitmap to the folder and puts it on the clipboard (which then owns it), each as the settings say.
/// Returns the file's path ("": none wanted) when anything worked; None also when a wanted file was not written: the bar is
/// told that itself. `app`: what %window stands for. `file`: the user asked for one, whatever the settings say.
pub(crate) unsafe fn save_bitmap(bmp: HBITMAP, app: &str, file: bool) -> Option<String> {
    use windows_sys::Win32::System::DataExchange::{CloseClipboard, EmptyClipboard, SetClipboardData};
    let disk = file || opt(Opt::ShotNoFile) == 0;
    let saved = if disk { save_file(bmp, app).unwrap_or_default() } else { String::new() };
    let mut clip = false;
    if (opt(Opt::ShotNoClip) == 0 || !disk) && crate::hist::open_clipboard(BAR.load(Relaxed) as HWND) {
        EmptyClipboard();
        clip = !SetClipboardData(2, bmp as _).is_null(); // CF_BITMAP: the clipboard owns the bitmap from here on
        CloseClipboard();
    }
    if !clip {
        DeleteObject(bmp);
    }
    // posted: the bar says it after whatever the caller says about a None
    shotcfg::outcome(disk, saved, clip, false).unwrap_or_else(|on_clipboard| {
        PostMessageW(BAR.load(Relaxed) as HWND, SNIP, 12, on_clipboard as isize);
        None
    })
}
