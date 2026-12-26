//! Visual clipboard history (`Win+V` without Explorer, `Ctrl+Alt+V` fallback, or `topbar.exe --clipboard`):
//! keeps recent texts, links, hex colors, file drops, and images, skipping copies marked private by
//! Windows clipboard privacy formats. Text/links/files stay in memory; deduplicated image thumbnails
//! and `debug.log` live in `%LOCALAPPDATA%\WinRust\clipboard\`, and the toggle-off marker lives at
//! `%APPDATA%\topbar-clipboard-off.txt`.
use std::{
    cell::{Cell, RefCell},
    mem::{size_of, zeroed},
    ptr::{null, null_mut},
    sync::{Mutex, atomic::{AtomicBool, AtomicIsize, Ordering}},
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::{Dwm::*, Gdi::*},
    System::{DataExchange::*, LibraryLoader::GetModuleHandleW, Memory::*},
    UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};

pub(super) const MAX: usize = 25;
pub(super) const CF_DIB: u32 = 8;
pub(super) const CF_UNICODETEXT: u32 = 13;
pub(super) const CF_HDROP: u32 = 15;
pub(super) const MAX_RAW_IMAGE_BYTES: usize = 128 * 1024 * 1024; // as copied: a 4K screen is 32 MB, two are 64
pub(super) const MAX_IMAGE_BYTES: usize = 24 * 1024 * 1024; // as kept: packed
pub(super) const MAX_TOTAL_IMAGE_BYTES: usize = 32 * 1024 * 1024; // as kept: packed
pub(super) const MAX_TEXT_UNITS: usize = 1024 * 1024; // UTF-16 units; a longer copy is left out of history, not cut

// Panel layout in logical pixels (scaled by crate::sc).
pub(super) const PANEL_W: i32 = 396;
pub(super) const PANEL_MAX_H: i32 = 528;
pub(super) const HEAD_H: i32 = 122;
pub(super) const FOOT_H: i32 = 26;
pub(super) const SEARCH_Y: i32 = 60;
pub(super) const SEARCH_H: i32 = 28;
pub(super) const TAB_Y: i32 = 92;
pub(super) const TAB_H: i32 = 24;
pub(super) const PAD_X: i32 = 14;
pub(super) const CARD_GAP: i32 = 8;
pub(super) const TEXT_CARD_H: i32 = 76;
const IMG_CARD_H: i32 = 108;
pub(super) const BTN_SZ: i32 = 26;
pub(super) const EMPTY_H: i32 = 168;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Content {
    Text(String),
    Files(Vec<String>),
    Image { dib: Packed, thumb: Vec<u8>, w: i32, h: i32 },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub content: Content,
    pub pinned: bool,
    protected: bool,
    order: u64,
    pub(super) thumb_hash: u64,
}

impl Entry {
    fn kept(&self) -> bool { self.pinned || self.protected }
    pub(super) fn image_bytes(&self) -> usize {
        match &self.content {
            Content::Image { dib, thumb, .. } => dib.size() + thumb.len(),
            Content::Text(_) | Content::Files(_) => 0,
        }
    }

    pub(super) fn card_height(&self) -> i32 {
        match self.content {
            Content::Text(_) | Content::Files(_) => TEXT_CARD_H,
            Content::Image { .. } => IMG_CARD_H,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Hit {
    Close,
    Clear,
    Toggle,
    Tab(classify::Category),
    Card(usize),
    Remove(usize),
    Protect(usize),
    Pin(usize),
}

pub(super) struct PanelState {
    pub(super) hwnd: HWND,
    pub(super) bar: HWND,
    pub(super) target: HWND,
    pub(super) scroll: i32,
    pub(super) sel: usize,
    pub(super) query: String,
    pub(super) cat: classify::Category,
    pub(super) hover: Option<Hit>,
    pub(super) tracking: bool,
    pub(super) dragging: bool,
}

thread_local! {
    pub(super) static HIST: RefCell<Vec<Entry>> = const { RefCell::new(Vec::new()) };
    pub(super) static PANEL: RefCell<Option<PanelState>> = const { RefCell::new(None) };
    pub(super) static CLASS_READY: Cell<bool> = const { Cell::new(false) };
}

/// Starts listening (`WM_CLIPBOARDUPDATE` comes to `bar`) and logs registration status.
pub unsafe fn init(bar: HWND) {
    let ok = AddClipboardFormatListener(bar) != 0;
    let err = if ok { 0 } else { GetLastError() };
    let dir = disk::cache_dir().map(|d| d.display().to_string()).unwrap_or_else(|| "<unset>".into());
    disk::debug_log(&format!("hist::init listener_ok={ok} err={err} enabled={} cache_dir={dir}", disk::is_enabled()));
}

/// Returns `true` for `topbar.exe --clipboard`.
pub(crate) fn parse_cli_clipboard(argv: &[String]) -> bool {
    argv.get(1).map(String::as_str) == Some("--clipboard")
}

/// Handles `topbar.exe --clipboard`: toggles the visual clipboard panel on the
/// running bar instance via `WIN_V` (works even while Explorer owns `Win+V`).
pub(crate) unsafe fn handle_cli(argv: &[String]) -> bool {
    if !parse_cli_clipboard(argv) {
        return false;
    }
    let hw = FindWindowW(crate::wide("topbar").as_ptr(), null());
    if hw.is_null() {
        disk::debug_log("cli --clipboard target=missing");
        std::process::exit(1);
    }
    let posted = PostMessageW(hw, crate::WIN_V, 0, 0) != 0;
    let err = if posted { 0 } else { GetLastError() };
    disk::debug_log(&format!("cli --clipboard target=found posted={posted} err={err}"));
    if !posted {
        std::process::exit(1);
    }
    true
}

pub unsafe fn invalidate() {
    PANEL.with_borrow(|p| {
        if let Some(s) = p.as_ref() {
            InvalidateRect(s.hwnd, null(), 0);
        }
    });
}

/// True while the no-activate panel is open; the keyboard hook thread calls this to decide
/// whether to route typing, Ctrl shortcuts, and navigation keys to it instead of the focused window.
pub fn is_open() -> bool {
    PANEL_HW.load(Ordering::SeqCst) != 0
}

/// Keys the clipboard popup owns while open (navigation, filter typing, Ctrl+Tab, Ctrl+P, Ctrl+Enter).
pub fn wants_key(vk: u16, ctrl: bool) -> bool {
    if ctrl {
        return matches!(vk, VK_TAB | VK_RETURN | VK_BACK | 0x50 | 0x55);
    }
    matches!(
        vk,
        VK_UP | VK_DOWN | VK_HOME | VK_END | VK_PRIOR | VK_NEXT | VK_RETURN | VK_DELETE | VK_ESCAPE | VK_BACK | VK_SPACE
            | 0x30..=0x39 | 0x41..=0x5A | 0x60..=0x6F | 0xBA..=0xC0 | 0xDB..=0xDF | 0xE2
    )
}

/// Forward a key press from the low-level keyboard hook to the non-activating popup.
pub unsafe fn forward_key(vk: u16, scan: u16, ctrl: bool, shift: bool, altgr: bool) -> bool {
    let hw = PANEL_HW.load(Ordering::SeqCst) as HWND;
    if hw.is_null() {
        return false;
    }
    let mods = (ctrl as isize) | ((shift as isize) << 1) | ((altgr as isize) << 2);
    PostMessageW(hw, KEY, vk as usize, (scan as isize) | (mods << 16)) != 0
}

pub(super) fn empty_hint(snip: winrust_common::shortcuts::Shortcut) -> String {
    if snip.is_none() {
        winrust_common::t!("Скопируйте текст или сделайте скриншот, чтобы сохранить изображение", "Copy text or take a screenshot to save an image", ar: "انسخ نصًا أو التقط لقطة شاشة لحفظ صورة", ja: "テキストのコピーやスクリーンショットで画像を保存できます", pt: "Copie texto ou faça uma captura de tela para salvar uma imagem", zh: "复制文本或截图以保存图片", es: "Copia texto o haz una captura de pantalla para guardar una imagen", de: "Text kopieren oder einen Screenshot für ein Bild machen", fr: "Copiez du texte ou faites une capture d’écran pour une image", tr: "Metin kopyala veya görsel kaydetmek için ekran görüntüsü al", tw: "複製文字或擷取螢幕畫面以儲存圖片", uk: "Скопіюйте текст або зробіть знімок екрана, щоб зберегти зображення").into()
    } else {
        winrust_common::tf!("Скопируйте текст или сделайте скриншот ({})", "Copy text or press {} to save an image", ar: "انسخ نصًا أو اضغط {} لحفظ صورة", ja: "テキストのコピーや {} で画像を保存できます", pt: "Copie texto ou use {} para salvar uma imagem", zh: "复制文本或按 {} 截取图片", es: "Copia texto o pulsa {} para guardar una imagen", de: "Text kopieren oder {} für ein Bild drücken", fr: "Copiez du texte ou utilisez {} pour une image", tr: "Metin kopyala veya {} ile görsel yakala", tw: "複製文字或按 {} 擷取圖片", uk: "Скопіюйте текст або зробіть знімок екрана ({})", snip.format())
    }
}

mod classify;
mod clipboard;
mod disk;
mod draw;
mod layout;
pub(crate) use layout::clamp_to_work;
mod pack;
mod panel;
mod store;
mod wnd;
#[cfg(test)]
mod hist_tests;

pub use clipboard::{KEY, READ, on_update, read_done};
pub(crate) use clipboard::{get_text_capped, open as open_clipboard, set_text};
use clipboard::PANEL_HW;
pub(crate) use disk::debug_log;
use pack::Packed;
pub use panel::show;

#[cfg(test)]
mod cli_tests {
    use super::parse_cli_clipboard;

    #[test]
    fn parses_clipboard_cli_flag() {
        let s = |xs: &[&str]| xs.iter().map(|v| v.to_string()).collect::<Vec<_>>();
        assert!(parse_cli_clipboard(&s(&["topbar.exe", "--clipboard"])));
        assert!(!parse_cli_clipboard(&s(&["topbar.exe"])));
        assert!(!parse_cli_clipboard(&s(&["topbar.exe", "--restore"])));
        assert!(!parse_cli_clipboard(&s(&["topbar.exe", "--hook", "--clipboard"])));
    }
}
