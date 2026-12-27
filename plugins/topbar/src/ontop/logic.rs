//! Pure, host-testable logic for Always-on-Top Pin (`feat/smooth-ontop`):
//! CLI parsing, shell-window exclusion, toggle state tracking, overlay border
//! geometry, pin-list persistence (HWND integers only), and capped privacy-safe
//! logging to `%LOCALAPPDATA%\WinRust\ontop.log` (never window titles).

use std::collections::HashSet;
use std::io::Write;
use std::path::{Path, PathBuf};

const LOG_FILE: &str = "ontop.log";
const PINS_FILE: &str = "ontop-pins.txt";
pub(super) const MAX_LOG_BYTES: u64 = 128 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CliAction {
    None,
    Toggle,
    Restore,
}

/// Parses `topbar.exe --ontop` (toggle active window) and `--restore` (clean up pins).
pub(crate) fn parse_cli(argv: &[String]) -> CliAction {
    match argv.get(1).map(String::as_str) {
        Some("--ontop") => CliAction::Toggle,
        Some("--restore") => CliAction::Restore,
        _ => CliAction::None,
    }
}

/// Window classes that must never be pinned topmost (shell, taskbar, desktop, and bar popups).
pub(super) fn is_shell_class(class: &str) -> bool {
    const EXCLUDED: &[&str] = &[
        "Shell_TrayWnd",
        "Shell_SecondaryTrayWnd",
        "Progman",
        "WorkerW",
        "topbar",
        "topbar_ontop_border",
        "topbar_trayfly",
        "topbar_tip",
        "topbar_alttab",
        "topbar_preview",
        "topbar_hist",
        "topbar_notes",
        "topbar_colorpick",
        "DV2ControlHost",
        "TaskListThumbnailWnd",
        "NotifyIconOverflowWindow",
        "MultitaskingViewFrame",
        "ForegroundStaging",
    ];
    EXCLUDED.iter().any(|c| c.eq_ignore_ascii_case(class))
}

/// Returns `true` only when `hwnd` is a valid, visible, non-shell, non-self user window.
pub(super) fn can_pin_window(valid: bool, visible: bool, own_pid: bool, class: &str) -> bool {
    valid && visible && !own_pid && !is_shell_class(class)
}

/// Tracks currently pinned HWNDs and signals whether tracking hooks/timers should run.
#[derive(Default)]
pub(super) struct PinState {
    pins: HashSet<isize>,
}

impl PinState {
    /// Toggles `hwnd`. Returns `true` if now pinned, `false` if unpinned.
    pub(super) fn toggle(&mut self, hwnd: isize) -> bool {
        if self.pins.remove(&hwnd) {
            false
        } else {
            self.pins.insert(hwnd);
            true
        }
    }

    pub(super) fn remove(&mut self, hwnd: isize) -> bool {
        self.pins.remove(&hwnd)
    }

    pub(super) fn contains(&self, hwnd: isize) -> bool {
        self.pins.contains(&hwnd)
    }

    /// Tracking hooks/timers are only active while at least one window is pinned.
    pub(super) fn needs_tracking(&self) -> bool {
        !self.pins.is_empty()
    }

    pub(super) fn snapshot(&self) -> Vec<isize> {
        let mut v: Vec<isize> = self.pins.iter().copied().collect();
        v.sort_unstable();
        v
    }

    pub(super) fn drain(&mut self) -> Vec<isize> {
        let v = self.snapshot();
        self.pins.clear();
        v
    }
}

/// Computes the outer overlay rectangle `[x, y, w, h]` surrounding a window's frame rect
/// `[l, t, r, b]` with a border of `thickness` pixels sitting directly outside the frame.
pub(super) fn border_window_rect(win_rect: [i32; 4], thickness: i32) -> Option<[i32; 4]> {
    let [l, t, r, b] = win_rect;
    let bw = r - l;
    let bh = b - t;
    if bw <= 0 || bh <= 0 {
        return None;
    }
    let th = thickness.max(1);
    Some([l - th, t - th, bw + th * 2, bh + th * 2])
}

/// Returns `true` when the accent border overlay should be visible for the pinned window.
pub(super) fn should_show_overlay(valid: bool, visible: bool, iconic: bool, cloaked: bool, rect: [i32; 4]) -> bool {
    valid && visible && !iconic && !cloaked && rect[2] > rect[0] && rect[3] > rect[1]
}

/// Formats pinned HWNDs (integers only — never titles) for crash-safe `--restore`.
pub(super) fn format_pin_list(pins: &[isize]) -> String {
    pins.iter().map(|h| h.to_string()).collect::<Vec<_>>().join("\n")
}

/// Parses pinned HWNDs from `ontop-pins.txt`, ignoring blank or malformed lines.
pub(super) fn parse_pin_list(text: &str) -> Vec<isize> {
    text.lines().filter_map(|l| l.trim().parse::<isize>().ok()).filter(|&h| h != 0).collect()
}

pub(super) fn data_dir() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("WinRust"))
}

pub(super) fn pins_path() -> Option<PathBuf> {
    data_dir().map(|d| d.join(PINS_FILE))
}

pub(super) fn log_line(msg: &str) {
    let Some(dir) = data_dir() else { return };
    append_log(&dir.join(LOG_FILE), msg);
}

pub(super) fn append_log(path: &Path, msg: &str) {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let truncate = std::fs::metadata(path).is_ok_and(|m| m.len() >= MAX_LOG_BYTES);
    let mut opts = std::fs::OpenOptions::new();
    opts.create(true).write(true);
    if truncate { opts.truncate(true); } else { opts.append(true); }
    if let Ok(mut f) = opts.open(path) {
        let ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
        let _ = writeln!(f, "[{ms}] pid={} {msg}", std::process::id());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ontop_and_restore_cli_flags() {
        let s = |xs: &[&str]| xs.iter().map(|v| v.to_string()).collect::<Vec<_>>();
        assert_eq!(parse_cli(&s(&["topbar.exe", "--ontop"])), CliAction::Toggle);
        assert_eq!(parse_cli(&s(&["topbar.exe", "--restore"])), CliAction::Restore);
        assert_eq!(parse_cli(&s(&["topbar.exe"])), CliAction::None);
        assert_eq!(parse_cli(&s(&["topbar.exe", "--notes"])), CliAction::None);
        assert_eq!(parse_cli(&s(&["topbar.exe", "--hook", "--ontop"])), CliAction::None);
    }

    #[test]
    fn excludes_shell_desktop_and_own_windows() {
        for cls in ["Shell_TrayWnd", "shell_secondarytraywnd", "Progman", "WorkerW", "topbar", "topbar_ontop_border", "topbar_notes"] {
            assert!(is_shell_class(cls), "expected excluded: {cls}");
            assert!(!can_pin_window(true, true, false, cls));
        }
        assert!(!can_pin_window(false, true, false, "Notepad"));
        assert!(!can_pin_window(true, false, false, "Notepad"));
        assert!(!can_pin_window(true, true, true, "Notepad"));
        assert!(can_pin_window(true, true, false, "Notepad"));
        assert!(can_pin_window(true, true, false, "ApplicationFrameWindow"));
    }

    #[test]
    fn pin_state_toggles_and_stops_tracking_when_empty() {
        let mut st = PinState::default();
        assert!(!st.needs_tracking());
        assert!(st.toggle(101));
        assert!(st.contains(101) && st.needs_tracking());
        assert!(st.toggle(202));
        assert_eq!(st.snapshot(), vec![101, 202]);
        assert!(!st.toggle(101));
        assert!(!st.contains(101) && st.needs_tracking());
        assert!(st.remove(202));
        assert!(!st.needs_tracking());
        assert!(!st.remove(999));
        assert!(st.toggle(303));
        assert_eq!(st.drain(), vec![303]);
        assert!(!st.needs_tracking());
    }

    #[test]
    fn border_rect_math_and_visibility() {
        assert_eq!(border_window_rect([100, 200, 500, 400], 3), Some([97, 197, 406, 206]));
        assert_eq!(border_window_rect([10, 10, 10, 50], 3), None);
        assert_eq!(border_window_rect([10, 20, 30, 40], 0), Some([9, 19, 22, 22]));
        assert!(should_show_overlay(true, true, false, false, [0, 0, 100, 100]));
        assert!(!should_show_overlay(true, true, true, false, [0, 0, 100, 100]));
        assert!(!should_show_overlay(true, true, false, true, [0, 0, 100, 100]));
        assert!(!should_show_overlay(false, true, false, false, [0, 0, 100, 100]));
        assert!(!should_show_overlay(true, true, false, false, [50, 50, 50, 90]));
    }

    #[test]
    fn pin_list_round_trips_and_skips_junk() {
        let raw = format_pin_list(&[1234, 5678]);
        assert_eq!(parse_pin_list(&raw), vec![1234, 5678]);
        assert_eq!(parse_pin_list("42\n\n0\nnot-a-num\n99\n"), vec![42, 99]);
    }

    #[test]
    fn log_appends_and_caps_at_128kb() {
        let dir = std::env::temp_dir().join(format!("winrust-ontop-log-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join(LOG_FILE);
        append_log(&path, "init ok=true");
        append_log(&path, "toggle pinned=true");
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("init ok=true") && text.contains("toggle pinned=true"));
        std::fs::write(&path, vec![b'x'; MAX_LOG_BYTES as usize]).unwrap();
        append_log(&path, "after-cap");
        let capped = std::fs::read_to_string(&path).unwrap();
        assert!(capped.contains("after-cap") && capped.len() < 1024);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
