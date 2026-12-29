use super::*;

/// `%APPDATA%\winrust-desktop-primary.txt`: when it exists, the Show desktop shortcut (Win+D or its remap) shows the
/// primary monitor's desktop only (the bar's choice). The menu, the bar's corner and the touchpad always use every
/// monitor.
fn primary_marker() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|a| PathBuf::from(a).join("winrust-desktop-primary.txt"))
}

/// True when the Show desktop shortcut works on the primary monitor only.
pub fn primary_only() -> bool {
    primary_marker().is_some_and(|f| marked(&f))
}

pub fn set_primary_only(on: bool) {
    if let Some(f) = primary_marker() {
        mark(&f, on);
    }
}

pub(super) fn marked(f: &Path) -> bool {
    f.exists()
}

pub(super) fn mark(f: &Path, on: bool) {
    let _ = if on { crate::user_fs::write(f, "1") } else { crate::user_fs::remove_file(f) };
}

/// What the Show desktop shortcut runs: every monitor, or the primary one only.
pub fn shortcut_action(primary_only: bool) -> fn() {
    if primary_only { toggle_primary } else { toggle }
}

/// The Show desktop shortcut. The choice is read at every press, so a change in the settings applies at the next one.
pub fn toggle_shortcut() {
    shortcut_action(primary_only())();
}
