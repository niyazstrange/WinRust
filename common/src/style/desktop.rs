//! Appearance shared by Smooth and the desktop apps. Refresh on Windows broadcasts, never while painting.
use std::cell::Cell;
use crate::reg::get_dword;

#[derive(Clone, Copy, PartialEq)]
struct Preferences {
    light: bool,
    accent: Option<u32>,
    text: u32,
}

fn read() -> Preferences {
    Preferences {
        light: super::windows_looks::windows_is_light(),
        accent: if super::high_contrast() { None } else { get_dword(r"HKCU\Software\Microsoft\Windows\DWM", "AccentColor").map(|n| n & 0xffffff) },
        text: get_dword(r"HKCU\Software\Microsoft\Accessibility", "TextScaleFactor").unwrap_or(100),
    }
}

thread_local! { static CURRENT: Cell<Preferences> = Cell::new(read()); }

pub fn refresh() -> bool {
    let new = read();
    CURRENT.replace(new) != new
}

/// Keep the fixed-height GDI and DirectWrite rows legible. Never scale the window or taskbar.
pub fn text_scale() -> f32 {
    CURRENT.get().text.clamp(100, 120) as f32 / 100.0
}

pub fn accent(fallback: u32) -> u32 {
    CURRENT.get().accent.unwrap_or(fallback)
}

pub fn automatic() -> bool {
    super::style() == super::Style::Normal && !super::following_windows()
        && super::custom_colors().is_none() && super::atmos::current().is_none()
}

pub fn windows_style() -> super::Style {
    if CURRENT.get().light { super::Style::Win11Light } else { super::Style::Win11Dark }
}
