//! Win32 click-through hollow accent border overlay window and frame helpers
//! for Always-on-Top pinned windows.

use std::cell::Cell;
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::{Dwm::DwmGetWindowAttribute, Gdi::*},
    System::LibraryLoader::GetModuleHandleW,
    UI::{HiDpi::GetDpiForWindow, WindowsAndMessaging::*},
};
use super::logic::log_line;

const OVERLAY_CLASS: &str = "topbar_ontop_border";
const DWMWA_EXTENDED_FRAME_BOUNDS: u32 = 9;
const DWMWA_CLOAKED: u32 = 14;
const RGN_DIFF: i32 = 4;
const BASE_THICKNESS: i32 = 3;
const FALLBACK_ACCENT: u32 = 0x00F8_BD38; // COLORREF BGR for #38BDF8 sky blue

thread_local! {
    static CLASS_READY: Cell<bool> = const { Cell::new(false) };
}

fn accent_color() -> u32 {
    let c = winrust_common::style::pal().accent;
    if c == 0 { FALLBACK_ACCENT } else { c }
}

unsafe extern "system" fn overlay_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_ERASEBKGND => 1,
        WM_NCHITTEST => HTTRANSPARENT as isize,
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = zeroed();
            let dc = BeginPaint(hwnd, &mut ps);
            let mut rc: RECT = zeroed();
            if GetClientRect(hwnd, &mut rc) != 0 {
                let brush = CreateSolidBrush(accent_color());
                if !brush.is_null() {
                    FillRect(dc, &rc, brush);
                    DeleteObject(brush as _);
                }
            }
            EndPaint(hwnd, &ps);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

unsafe fn ensure_class() -> bool {
    if CLASS_READY.get() {
        return true;
    }
    let class = crate::wide(OVERLAY_CLASS);
    let wc = WNDCLASSW {
        lpfnWndProc: Some(overlay_proc),
        hInstance: GetModuleHandleW(null()),
        lpszClassName: class.as_ptr(),
        ..zeroed()
    };
    if RegisterClassW(&wc) == 0 && GetLastError() != ERROR_CLASS_ALREADY_EXISTS {
        log_line(&format!("overlay register_class failed err={}", GetLastError()));
        return false;
    }
    CLASS_READY.set(true);
    true
}

pub(super) unsafe fn window_class(hwnd: HWND) -> String {
    let mut buf = [0u16; 96];
    let n = GetClassNameW(hwnd, buf.as_mut_ptr(), buf.len() as i32).max(0) as usize;
    String::from_utf16_lossy(&buf[..n])
}

pub(super) unsafe fn window_frame(hwnd: HWND) -> RECT {
    let mut rc: RECT = zeroed();
    let hr = DwmGetWindowAttribute(
        hwnd,
        DWMWA_EXTENDED_FRAME_BOUNDS,
        (&mut rc as *mut RECT).cast(),
        size_of::<RECT>() as u32,
    );
    if hr != 0 {
        GetWindowRect(hwnd, &mut rc);
    }
    rc
}

pub(super) unsafe fn is_cloaked(hwnd: HWND) -> bool {
    let mut cloaked = 0u32;
    DwmGetWindowAttribute(hwnd, DWMWA_CLOAKED, (&mut cloaked as *mut u32).cast(), 4) == 0 && cloaked != 0
}

pub(super) unsafe fn border_thickness(target: HWND) -> i32 {
    let dpi = GetDpiForWindow(target).max(96) as f32 / 96.0;
    (BASE_THICKNESS as f32 * dpi).round().max(2.0) as i32
}

pub(super) unsafe fn create_overlay() -> HWND {
    if !ensure_class() {
        return null_mut();
    }
    let class = crate::wide(OVERLAY_CLASS);
    let ex = WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST;
    let hw = CreateWindowExW(ex, class.as_ptr(), null(), WS_POPUP, 0, 0, 1, 1, null_mut(), null_mut(), GetModuleHandleW(null()), null());
    if !hw.is_null() {
        SetLayeredWindowAttributes(hw, 0, 235, LWA_ALPHA);
    } else {
        log_line(&format!("overlay create failed err={}", GetLastError()));
    }
    hw
}

pub(super) unsafe fn apply_hollow_region(ov: HWND, w: i32, h: i32, th: i32) {
    let outer = CreateRectRgn(0, 0, w, h);
    if outer.is_null() {
        return;
    }
    let inner = CreateRectRgn(th, th, (w - th).max(th), (h - th).max(th));
    if !inner.is_null() {
        CombineRgn(outer, outer, inner, RGN_DIFF);
        DeleteObject(inner as _);
    }
    // Windows owns `outer` on success.
    if SetWindowRgn(ov, outer, 1) == 0 {
        DeleteObject(outer as _);
    }
}
