//! Reduced-motion and opt-out controls for topbar animations (clean-room MIT / Apache-2.0):
//! respects Windows' `SPI_GETCLIENTAREAANIMATION`, the `--no-anim` CLI flag, and the
//! persistent `%APPDATA%\topbar-anim-off.txt` marker.

use std::io::Write;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

pub(crate) const OFF_MARKER: &str = "topbar-anim-off.txt";
const LOG_FILE: &str = "anim.log";
const MAX_LOG_BYTES: u64 = 64 * 1024;
static CLI_NO_ANIM: AtomicBool = AtomicBool::new(false);

pub(crate) fn parse_no_anim_flag(argv: &[String]) -> bool {
    argv.iter().skip(1).any(|a| a == "--no-anim")
}

/// Applies `--no-anim` without exiting so the bar launches with all animations snapped.
pub(crate) fn apply_cli_flags(argv: &[String]) {
    if parse_no_anim_flag(argv) {
        CLI_NO_ANIM.store(true, Relaxed);
    }
}

pub(crate) fn marker_off() -> bool {
    crate::appdata_file(OFF_MARKER).exists()
}

pub(crate) fn effective_enabled(system_on: bool, cli_off: bool, marker_off: bool) -> bool {
    system_on && !cli_off && !marker_off
}

/// Effective animation gate: Windows "Animation effects" AND no `--no-anim` AND no opt-out marker.
pub(crate) fn enabled() -> bool {
    effective_enabled(
        winrust_common::motion::enabled(),
        CLI_NO_ANIM.load(Relaxed),
        marker_off(),
    )
}

pub(crate) fn log_event(msg: &str) {
    if let Some(base) = std::env::var_os("LOCALAPPDATA") {
        append_log(&std::path::PathBuf::from(base).join("WinRust").join(LOG_FILE), msg);
    }
}

pub(crate) fn log_status() {
    let sys = winrust_common::motion::enabled();
    let cli = CLI_NO_ANIM.load(Relaxed);
    let mark = marker_off();
    log_event(&format!("anim::init enabled={} sys={sys} cli_off={cli} marker_off={mark}", effective_enabled(sys, cli, mark)));
}

fn append_log(path: &Path, msg: &str) {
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
    fn no_anim_flag_and_effective_gate() {
        let args = |xs: &[&str]| xs.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert!(parse_no_anim_flag(&args(&["topbar.exe", "--no-anim"])));
        assert!(parse_no_anim_flag(&args(&["topbar.exe", "--try", "--no-anim"])));
        assert!(!parse_no_anim_flag(&args(&["topbar.exe"])));
        assert!(!parse_no_anim_flag(&args(&["--no-anim"])));

        assert!(effective_enabled(true, false, false));
        for (s, c, m) in [(false, false, false), (true, true, false), (true, false, true), (false, true, true)] {
            assert!(!effective_enabled(s, c, m));
        }
    }

    #[test]
    fn anim_log_caps_size() {
        let dir = std::env::temp_dir().join(format!("winrust-anim-log-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let p = dir.join(LOG_FILE);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(&p, vec![b'z'; MAX_LOG_BYTES as usize]).unwrap();
        append_log(&p, "anim-ok");
        let text = std::fs::read_to_string(&p).unwrap();
        assert!(text.contains("anim-ok") && text.len() < 1024);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
