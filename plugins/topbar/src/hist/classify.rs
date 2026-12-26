//! Pure classification, search filtering, category tabs, and privacy gating
//! for clipboard history (clean-room MIT / Apache-2.0 implementation).

use super::{Content, Entry};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Category {
    #[default]
    All,
    Images,
    Text,
    Files,
}

impl Category {
    pub(super) const ALL: [Category; 4] = [Category::All, Category::Images, Category::Text, Category::Files];

    pub(super) fn next(self) -> Self {
        match self {
            Self::All => Self::Images,
            Self::Images => Self::Text,
            Self::Text => Self::Files,
            Self::Files => Self::All,
        }
    }

    pub(super) fn prev(self) -> Self {
        match self {
            Self::All => Self::Files,
            Self::Images => Self::All,
            Self::Text => Self::Images,
            Self::Files => Self::Text,
        }
    }

    pub(super) fn label(self) -> &'static str {
        match self {
            Self::All => winrust_common::t!("Все", "All", tw: "全部"),
            Self::Images => winrust_common::t!("Фото", "Images", tw: "圖片"),
            Self::Text => winrust_common::t!("Текст", "Text", tw: "文字"),
            Self::Files => winrust_common::t!("Файлы", "Files", tw: "檔案"),
        }
    }
}

/// Returns the trimmed URL when the entire text is a single `http://` or `https://` link.
pub(super) fn detect_url(raw: &str) -> Option<&str> {
    let t = raw.trim();
    let rest = t.strip_prefix("https://").or_else(|| t.strip_prefix("http://"))?;
    (!rest.is_empty() && rest.contains('.') && !t.chars().any(char::is_whitespace)).then_some(t)
}

/// Parses `#rgb`, `#rrggbb`, or `#rrggbbaa` (only when the whole trimmed string is that color).
pub(super) fn parse_color_rgb(raw: &str) -> Option<(u8, u8, u8)> {
    let hex = raw.trim().strip_prefix('#')?;
    if !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let byte = |s: &str| u8::from_str_radix(s, 16).ok();
    match hex.len() {
        3 => {
            let b = hex.as_bytes();
            let dup = |c: u8| {
                let n = char::from(c).to_digit(16)? as u8;
                Some(n * 17)
            };
            Some((dup(b[0])?, dup(b[1])?, dup(b[2])?))
        }
        6 | 8 => Some((byte(&hex[0..2])?, byte(&hex[2..4])?, byte(&hex[4..6])?)),
        _ => None,
    }
}

/// Converts a parsed hex color into a Win32 `COLORREF` (`0x00BBGGRR`).
pub(super) fn parse_hex_color(raw: &str) -> Option<u32> {
    let (r, g, b) = parse_color_rgb(raw)?;
    Some(winrust_common::style::rgb(r, g, b))
}

pub(super) fn is_image_file(path: &str) -> bool {
    let ext = path
        .rsplit(['\\', '/'])
        .next()
        .and_then(|name| name.rsplit_once('.'))
        .map(|(_, e)| e.to_ascii_lowercase());
    matches!(ext.as_deref(), Some("png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "tif" | "tiff" | "heic" | "avif" | "ico"))
}

/// Central privacy gate: blocks capture when an exclusion format is present
/// (`ExcludeClipboardContentFromMonitorProcessing` / `Clipboard Viewer Ignore`)
/// or when `CanIncludeInClipboardHistory` carries a zero DWORD.
pub(super) fn privacy_allows(excluded_format: bool, can_include_dword: Option<&[u8]>) -> bool {
    if excluded_format {
        return false;
    }
    match can_include_dword {
        Some(b) if b.len() >= 4 => u32::from_le_bytes([b[0], b[1], b[2], b[3]]) != 0,
        _ => true,
    }
}

pub(super) fn entry_matches_category(content: &Content, cat: Category) -> bool {
    match cat {
        Category::All => true,
        Category::Images => match content {
            Content::Image { .. } => true,
            Content::Files(files) => files.iter().any(|p| is_image_file(p)),
            Content::Text(_) => false,
        },
        Category::Text => matches!(content, Content::Text(_)),
        Category::Files => matches!(content, Content::Files(_)),
    }
}

/// Case-insensitive multi-word AND filter over entry text, filenames, dimensions, and type tags.
pub(super) fn entry_matches_query(content: &Content, query: &str) -> bool {
    let terms: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    if terms.is_empty() {
        return true;
    }
    let hay = match content {
        Content::Text(s) => {
            let mut h: String = s.chars().take(20_000).collect();
            if detect_url(s).is_some() {
                h.push_str("\nlink url");
            }
            if parse_color_rgb(s).is_some() {
                h.push_str("\ncolor colour hex swatch");
            }
            h.to_lowercase()
        }
        Content::Files(files) => {
            let mut h = files.join("\n");
            h.push_str("\nfile files");
            if files.iter().any(|p| is_image_file(p)) {
                h.push_str(" image picture");
            }
            h.to_lowercase()
        }
        Content::Image { w, h, .. } => format!("image picture photo {w}x{h} {w}×{h}"),
    };
    terms.iter().all(|t| hay.contains(t.as_str()))
}

pub(super) fn filtered_indices(v: &[Entry], query: &str, cat: Category) -> Vec<usize> {
    v.iter()
        .enumerate()
        .filter(|(_, e)| entry_matches_category(&e.content, cat) && entry_matches_query(&e.content, query))
        .map(|(i, _)| i)
        .collect()
}

pub(super) fn file_name(path: &str) -> &str {
    path.rsplit(['\\', '/']).next().unwrap_or(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hist::pack::Packed;
    use crate::hist::store::push;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{VK_BACK, VK_ESCAPE, VK_RETURN, VK_TAB};

    #[test]
    fn category_cycles_forward_and_backward() {
        assert_eq!(Category::All.next(), Category::Images);
        assert_eq!(Category::Images.next(), Category::Text);
        assert_eq!(Category::Text.next(), Category::Files);
        assert_eq!(Category::Files.next(), Category::All);
        assert_eq!(Category::All.prev(), Category::Files);
        assert_eq!(Category::Files.prev(), Category::Text);
    }

    #[test]
    fn detects_urls_and_hex_colors_strictly() {
        assert_eq!(detect_url(" https://example.com/path "), Some("https://example.com/path"));
        assert_eq!(detect_url("http://rust-lang.org"), Some("http://rust-lang.org"));
        assert_eq!(detect_url("https://no spaces.com"), None);
        assert_eq!(detect_url("just text"), None);
        assert_eq!(detect_url("https://localhost"), None);

        assert_eq!(parse_color_rgb("#fff"), Some((255, 255, 255)));
        assert_eq!(parse_color_rgb("#0f8"), Some((0, 255, 136)));
        assert_eq!(parse_color_rgb(" #1a2B3c "), Some((0x1a, 0x2b, 0x3c)));
        assert_eq!(parse_color_rgb("#112233ff"), Some((0x11, 0x22, 0x33)));
        assert_eq!(parse_color_rgb("#12345"), None);
        assert_eq!(parse_color_rgb("#gggggg"), None);
        assert_eq!(parse_color_rgb("color #fff"), None);
        assert!(parse_hex_color("#ff0000").is_some());
    }

    #[test]
    fn privacy_gate_blocks_excluded_formats_and_zero_dword() {
        assert!(!privacy_allows(true, None));
        assert!(!privacy_allows(true, Some(&1u32.to_le_bytes())));
        assert!(!privacy_allows(false, Some(&0u32.to_le_bytes())));
        assert!(privacy_allows(false, Some(&1u32.to_le_bytes())));
        assert!(privacy_allows(false, None));
        assert!(privacy_allows(false, Some(&[0, 0])));
    }

    #[test]
    fn category_and_search_filtering_work_across_all_types() {
        let mut v = Vec::new();
        push(&mut v, Content::Text("https://github.com/HuhDept/WinRust".into()));
        push(&mut v, Content::Text("#2288ff".into()));
        push(&mut v, Content::Files(vec![r"C:\shots\demo.png".into(), r"C:\notes.txt".into()]));
        push(&mut v, Content::Image { dib: Packed::new(vec![0u8; 64]), thumb: vec![], w: 640, h: 480 });
        assert_eq!(filtered_indices(&v, "", Category::All).len(), 4);
        assert_eq!(filtered_indices(&v, "", Category::Images).len(), 2); // image + .png file drop
        assert_eq!(filtered_indices(&v, "", Category::Text).len(), 2);
        assert_eq!(filtered_indices(&v, "", Category::Files).len(), 1);
        assert_eq!(filtered_indices(&v, "winrust link", Category::All).len(), 1);
        assert_eq!(filtered_indices(&v, "hex 2288", Category::Text).len(), 1);
        assert_eq!(filtered_indices(&v, "demo.png", Category::Files).len(), 1);
        assert_eq!(filtered_indices(&v, "640x480", Category::Images).len(), 1);
        assert!(filtered_indices(&v, "nonexistent", Category::All).is_empty());
    }

    #[test]
    fn wants_key_covers_clipboard_shortcuts_and_typing() {
        assert!(crate::hist::wants_key(VK_TAB, true));
        assert!(crate::hist::wants_key(VK_RETURN, true));
        assert!(crate::hist::wants_key(0x50, true)); // Ctrl+P
        assert!(crate::hist::wants_key(VK_BACK, true));
        assert!(!crate::hist::wants_key(0x43, true)); // leave Ctrl+C alone
        assert!(crate::hist::wants_key(VK_ESCAPE, false));
        assert!(crate::hist::wants_key(VK_RETURN, false));
        assert!(crate::hist::wants_key(0x41, false)); // typing 'a'
    }

    #[test]
    fn pinned_items_stay_first_when_filtered_and_deduplicated() {
        let mut v = Vec::new();
        push(&mut v, Content::Text("alpha link https://a.example".into()));
        push(&mut v, Content::Text("beta text".into()));
        push(&mut v, Content::Text("alpha two".into()));
        crate::hist::store::toggle_pin(&mut v, 2); // pin "alpha link ..."
        push(&mut v, Content::Text("alpha two".into())); // duplicate moves up below pin
        let idxs = filtered_indices(&v, "alpha", Category::Text);
        assert_eq!(idxs.len(), 2);
        assert!(v[idxs[0]].pinned);
        assert_eq!(v[idxs[1]].content, Content::Text("alpha two".into()));
    }
}
