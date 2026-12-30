//! Shared Windows appearance for WinRust's GDI windows. Configure once on
//! creation and again on appearance messages. No timers or per-frame registry I/O.
mod material;
mod pixels;

use std::cell::Cell;
use std::ptr::{null, null_mut};
use windows_sys::Win32::{
    Foundation::{HWND, RECT},
    Graphics::{Dwm::*, Gdi::*},
    UI::{Controls::*, WindowsAndMessaging::*},
};
use winrust_common::{reg::get_dword, style};

const PERSONALIZE: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
const DWM: &str = r"HKCU\Software\Microsoft\Windows\DWM";

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Appearance {
    accent: Option<u32>,
    pub transparent: bool,
    motion: bool,
    pub dark: bool,
}

impl Appearance {
    fn read() -> Self {
        let mut motion = 1i32;
        unsafe {
            SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, (&raw mut motion).cast(), 0);
        }
        let contrast = style::high_contrast();
        let accent = if contrast { None } else {
            get_dword(DWM, "AccentColor").map(|c| c & 0xffffff)
                .or_else(|| get_dword(DWM, "ColorizationColor").map(|c| c.swap_bytes() >> 8))
        };
        let transparent = !contrast && get_dword(PERSONALIZE, "EnableTransparency") != Some(0);
        Self { accent, transparent, motion: motion != 0, dark: get_dword(PERSONALIZE, "AppsUseLightTheme") == Some(0) }
    }
}

thread_local! {
    static LOOK: Cell<Appearance> = Cell::new(Appearance::read());
    // Each app has one primary frame per UI thread. Its child surfaces share it.
    static LIVE: Cell<Option<bool>> = const { Cell::new(None) };
}

pub fn refresh() -> bool {
    let now = Appearance::read();
    LOOK.replace(now) != now
}

pub fn system() -> Appearance { LOOK.get() }

impl Appearance {
    pub fn accent(self, fallback: u32) -> u32 { self.accent.unwrap_or(fallback) }
}

/// The system transient material is Desktop Acrylic (Windows 11 build 22621+).
/// Earlier builds, contrast themes and user-disabled transparency retain GDI.
pub unsafe fn frame(hwnd: HWND, dark: bool, allow: bool) {
    let look = LOOK.get();
    let set = |attribute: i32, value: i32| unsafe {
        DwmSetWindowAttribute(hwnd, attribute as u32, (&raw const value).cast(), 4) >= 0
    };
    set(DWMWA_TRANSITIONS_FORCEDISABLED, i32::from(!look.motion));
    let wanted = allow && look.transparent;
    let margins = MARGINS { cxLeftWidth: -1, cxRightWidth: -1, cyTopHeight: -1, cyBottomHeight: -1 };
    let live = wanted && set(DWMWA_SYSTEMBACKDROP_TYPE, DWMSBT_TRANSIENTWINDOW)
        && unsafe { DwmExtendFrameIntoClientArea(hwnd, &margins) >= 0 };
    if !live {
        set(DWMWA_SYSTEMBACKDROP_TYPE, DWMSBT_NONE);
        unsafe { DwmExtendFrameIntoClientArea(hwnd, &MARGINS::default()); }
    }
    LIVE.set(live.then_some(dark));
}

/// Copy only the invalid region. Work on a temporary top-down buffer so partial
/// repaints never premultiply a retained bitmap twice.
pub unsafe fn present(dst: HDC, src: HDC, bounds: RECT, base: u32, surface: u32) -> bool {
    unsafe {
        let mut clip = RECT::default();
        let mut r = bounds;
        if GetClipBox(dst, &mut clip) > 0 && IntersectRect(&mut r, &bounds, &clip) == 0 { return true; }
        let (w, h) = (r.right - r.left, r.bottom - r.top);
        if w <= 0 || h <= 0 { return true; }
        let copy = |dc| BitBlt(dc, r.left, r.top, w, h, src, r.left, r.top, SRCCOPY) != 0;
        let Some(dark) = LIVE.get() else { return copy(dst) };
        let mut dc = null_mut();
        let buf = BeginBufferedPaint(dst, &r, BPBF_TOPDOWNDIB, null(), &mut dc);
        if buf == 0 { return copy(dst); }
        let (mut bits, mut stride) = (null_mut(), 0);
        let ready = copy(dc) && GdiFlush() != 0 && GetBufferedPaintBits(buf, &mut bits, &mut stride) >= 0
            && !bits.is_null() && stride >= w;
        if ready {
            let inks = pixels::Inks::new(dark, base, surface);
            for y in 0..h {
                let row = bits.cast::<u32>().add(y as usize * stride as usize);
                inks.paint(std::slice::from_raw_parts_mut(row, w as usize));
            }
        }
        let result = EndBufferedPaint(buf, i32::from(ready));
        (ready && result >= 0) || copy(dst)
    }
}
