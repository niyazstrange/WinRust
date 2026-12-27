//! Storage, pruning, BMP encoding, placement, CLI parsing, and privacy-safe
//! logging for the floating Screenshot Shelf (clean-room MIT / Apache-2.0).

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::time::{SystemTime, UNIX_EPOCH};

pub(super) const MAX_UNPINNED: usize = 20;
pub(super) const MAX_AGE_SECS: u64 = 24 * 3600;
const DEBUG_LOG: &str = "debug.log";
const MAX_DEBUG_LOG_BYTES: u64 = 128 * 1024;
const TMP_PREFIX: &str = "snap-";
static SEQ: AtomicU32 = AtomicU32::new(1);

pub(super) fn parse_cli_snap(argv: &[String]) -> bool {
    argv.get(1).map(String::as_str) == Some("--snap")
}

pub(super) fn cache_dir() -> Option<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")?;
    Some(PathBuf::from(base).join("WinRust").join("screenshots"))
}

pub(super) fn pictures_dir() -> Option<PathBuf> {
    let home = std::env::var_os("USERPROFILE")?;
    Some(PathBuf::from(home).join("Pictures").join("Screenshots"))
}

pub(super) fn next_filename() -> String {
    let ms = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
    capture_filename(ms, SEQ.fetch_add(1, Relaxed))
}

pub(super) fn capture_filename(epoch_ms: u128, seq: u32) -> String {
    format!("{TMP_PREFIX}{epoch_ms}-{seq}.bmp")
}

pub(super) fn is_temp_capture_name(name: &str) -> bool {
    let low = name.to_ascii_lowercase();
    low.starts_with(TMP_PREFIX) && (low.ends_with(".bmp") || low.ends_with(".png"))
}

/// Returns filenames to delete: never deletes pinned items; removes unpinned items
/// older than `max_age_secs` or beyond the newest `max_keep` unpinned files.
pub(super) fn plan_prune(files: &[(String, u64, bool)], now_secs: u64, max_age_secs: u64, max_keep: usize) -> Vec<String> {
    let mut unpinned: Vec<(&str, u64)> = files
        .iter()
        .filter(|(name, _, pinned)| !pinned && is_temp_capture_name(name))
        .map(|(name, ts, _)| (name.as_str(), *ts))
        .collect();
    unpinned.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| b.0.cmp(a.0)));
    let mut remove = Vec::new();
    for (idx, (name, ts)) in unpinned.into_iter().enumerate() {
        let too_old = now_secs.saturating_sub(ts) > max_age_secs;
        let over_cap = idx >= max_keep;
        if too_old || over_cap {
            remove.push(name.to_string());
        }
    }
    remove
}

/// Bottom-right overlay position inside `work` (`[left, top, right, bottom]`),
/// above the taskbar and safely clamped on small/high-DPI monitors.
pub(super) fn shelf_rect(work: [i32; 4], card_w: i32, card_h: i32, margin: i32) -> (i32, i32, i32, i32) {
    let [l, t, r, b] = work;
    let w = card_w.max(1).min((r - l).max(1));
    let h = card_h.max(1).min((b - t).max(1));
    let x = (r - w - margin).max(l);
    let y = (b - h - margin).max(t);
    (x, y, w, h)
}

/// Prepends a 14-byte `BITMAPFILEHEADER` to a valid `BI_RGB` DIB byte buffer.
pub(super) fn encode_bmp_file(dib: &[u8]) -> Option<Vec<u8>> {
    if dib.len() < 40 {
        return None;
    }
    let header_sz = u32::from_le_bytes(dib[0..4].try_into().ok()?);
    if header_sz < 40 || header_sz as usize > dib.len() {
        return None;
    }
    let off_bits = 14u32.checked_add(header_sz)?;
    let total = 14u32.checked_add(u32::try_from(dib.len()).ok()?)?;
    let mut out = Vec::with_capacity(total as usize);
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&total.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&off_bits.to_le_bytes());
    out.extend_from_slice(dib);
    Some(out)
}

pub(super) fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, bytes)?;
    if let Err(e) = std::fs::rename(&tmp, path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    Ok(())
}

pub(super) fn save_to_pictures(src: &Path, filename: &str) -> Result<PathBuf, String> {
    let dir = pictures_dir().ok_or_else(|| "USERPROFILE unset".to_string())?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let dst = dir.join(filename);
    std::fs::copy(src, &dst).map_err(|e| e.to_string())?;
    Ok(dst)
}

pub(super) fn prune_dir(dir: &Path, pinned_name: Option<&str>) -> usize {
    let now_secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let Ok(rd) = std::fs::read_dir(dir) else { return 0 };
    let mut files = Vec::new();
    for item in rd.flatten() {
        let name = item.file_name().to_string_lossy().into_owned();
        if !is_temp_capture_name(&name) {
            continue;
        }
        let ts = item.metadata().ok().and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0);
        let pinned = pinned_name.is_some_and(|p| p.eq_ignore_ascii_case(&name));
        files.push((name, ts, pinned));
    }
    let mut removed = 0;
    for name in plan_prune(&files, now_secs, MAX_AGE_SECS, MAX_UNPINNED) {
        if std::fs::remove_file(dir.join(name)).is_ok() {
            removed += 1;
        }
    }
    removed
}

pub(crate) fn debug_log(msg: &str) {
    let Some(dir) = cache_dir() else { return };
    append_debug_log(&dir.join(DEBUG_LOG), msg);
}

fn append_debug_log(path: &Path, msg: &str) {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let truncate = std::fs::metadata(path).is_ok_and(|m| m.len() >= MAX_DEBUG_LOG_BYTES);
    let mut opts = std::fs::OpenOptions::new();
    opts.create(true).write(true);
    if truncate { opts.truncate(true); } else { opts.append(true); }
    if let Ok(mut f) = opts.open(path) {
        let ms = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
        let _ = writeln!(f, "[{ms}] pid={} {msg}", std::process::id());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filenames_and_cli_parsing() {
        let a = capture_filename(1_700_000_000_000, 1);
        let b = capture_filename(1_700_000_000_000, 2);
        assert_ne!(a, b);
        assert!(is_temp_capture_name(&a));
        assert!(is_temp_capture_name("snap-123.png"));
        assert!(!is_temp_capture_name("debug.log"));
        assert!(!is_temp_capture_name("other.bmp"));
        let args = |xs: &[&str]| xs.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert!(parse_cli_snap(&args(&["topbar.exe", "--snap"])));
        assert!(!parse_cli_snap(&args(&["topbar.exe"])));
        assert!(!parse_cli_snap(&args(&["topbar.exe", "--clipboard"])));
    }

    #[test]
    fn prune_keeps_pinned_and_enforces_age_and_cap() {
        let now = 100_000u64;
        let files = vec![
            ("snap-pinned.bmp".into(), now - MAX_AGE_SECS - 500, true),
            ("snap-old.bmp".into(), now - MAX_AGE_SECS - 1, false),
            ("snap-3.bmp".into(), now - 10, false),
            ("snap-2.bmp".into(), now - 20, false),
            ("snap-1.bmp".into(), now - 30, false),
        ];
        let drop_list = plan_prune(&files, now, MAX_AGE_SECS, 2);
        assert!(drop_list.contains(&"snap-old.bmp".to_string()));
        assert!(drop_list.contains(&"snap-1.bmp".to_string()));
        assert!(!drop_list.contains(&"snap-pinned.bmp".to_string()));
        assert!(!drop_list.contains(&"snap-3.bmp".to_string()));
        assert!(!drop_list.contains(&"snap-2.bmp".to_string()));
    }

    #[test]
    fn shelf_rect_places_bottom_right_and_clamps() {
        assert_eq!(shelf_rect([0, 0, 1920, 1032], 320, 220, 16), (1584, 796, 320, 220));
        assert_eq!(shelf_rect([100, 50, 300, 200], 320, 220, 16), (100, 50, 200, 150));
    }

    #[test]
    fn bmp_encoding_and_debug_log_cap() {
        let mut dib = vec![0u8; 44];
        dib[0..4].copy_from_slice(&40u32.to_le_bytes());
        let bmp = encode_bmp_file(&dib).unwrap();
        assert_eq!(&bmp[0..2], b"BM");
        assert_eq!(u32::from_le_bytes(bmp[2..6].try_into().unwrap()), 58);
        assert_eq!(u32::from_le_bytes(bmp[10..14].try_into().unwrap()), 54);
        assert!(encode_bmp_file(&[0u8; 10]).is_none());

        let dir = std::env::temp_dir().join(format!("winrust-snap-log-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let p = dir.join(DEBUG_LOG);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(&p, vec![b'a'; MAX_DEBUG_LOG_BYTES as usize]).unwrap();
        append_debug_log(&p, "fresh-entry");
        let text = std::fs::read_to_string(&p).unwrap();
        assert!(text.contains("fresh-entry") && text.len() < 1024);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
