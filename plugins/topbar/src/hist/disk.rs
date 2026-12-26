//! Local clipboard storage (clean-room MIT / Apache-2.0):
//! - Deduplicated image thumbnails (`thumb-<hash>.dib`) and `debug.log` live in
//!   `%LOCALAPPDATA%\WinRust\clipboard\` (never next to the executable).
//! - The toggle-off marker lives at `%APPDATA%\topbar-clipboard-off.txt` (matches
//!   WinRust's `appdata_file` convention).
//! - Text, link, hex-color, and file-drop entries stay in memory only.

use std::collections::HashSet;
use std::io::Write;
use std::path::{Path, PathBuf};

const OFF_MARKER: &str = "topbar-clipboard-off.txt";
const THUMB_PREFIX: &str = "thumb-";
const THUMB_EXT: &str = ".dib";
const DEBUG_LOG: &str = "debug.log";
const MAX_DEBUG_LOG_BYTES: u64 = 128 * 1024;

fn off_marker_path() -> PathBuf {
    crate::appdata_file(OFF_MARKER)
}

/// Returns `false` when clipboard history capture has been toggled off by the user.
pub(super) fn is_enabled() -> bool {
    !off_marker_path().exists()
}

pub(super) fn set_enabled(on: bool) {
    let path = off_marker_path();
    if on {
        let _ = std::fs::remove_file(path);
    } else {
        let _ = std::fs::write(path, "1");
    }
    debug_log(&format!("toggle enabled={on}"));
}

pub(super) fn cache_dir() -> Option<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")?;
    Some(PathBuf::from(base).join("WinRust").join("clipboard"))
}

/// Appends a diagnostic line (events, booleans, counts, Win32 error codes only —
/// never clipboard content) to `%LOCALAPPDATA%\WinRust\clipboard\debug.log`.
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
        let ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
        let _ = writeln!(f, "[{ms}] pid={} {msg}", std::process::id());
    }
}

/// Deterministic 64-bit FNV-1a hash for local thumbnail deduplication.
pub(super) fn content_hash(bytes: &[u8]) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

pub(super) fn thumb_filename(hash: u64) -> String {
    format!("{THUMB_PREFIX}{hash:016x}{THUMB_EXT}")
}

/// Stores a thumbnail DIB under `dir`, deduplicating by content hash and writing
/// atomically via a `.tmp` file. Returns `(hash, path, wrote_new)`.
pub(super) fn save_thumb_dedup(dir: &Path, bytes: &[u8]) -> Option<(u64, PathBuf, bool)> {
    if bytes.is_empty() {
        return None;
    }
    let hash = content_hash(bytes);
    let path = dir.join(thumb_filename(hash));
    if path.is_file() {
        return Some((hash, path, false));
    }
    std::fs::create_dir_all(dir).ok()?;
    let tmp = path.with_extension("tmp");
    if std::fs::write(&tmp, bytes).is_err() {
        let _ = std::fs::remove_file(&tmp);
        return None;
    }
    if std::fs::rename(&tmp, &path).is_err() {
        let _ = std::fs::remove_file(&tmp);
        if path.is_file() {
            return Some((hash, path, false));
        }
        return None;
    }
    Some((hash, path, true))
}

/// Removes cached thumbnail files whose hash is no longer referenced by `keep_hashes`.
pub(super) fn prune_unreferenced_thumbs(dir: &Path, keep_hashes: &[u64]) -> usize {
    let keep: HashSet<String> = keep_hashes.iter().copied().map(thumb_filename).collect();
    let Ok(rd) = std::fs::read_dir(dir) else { return 0 };
    let mut removed = 0;
    for item in rd.flatten() {
        let name = item.file_name();
        let name_s = name.to_string_lossy();
        if name_s.starts_with(THUMB_PREFIX) && name_s.ends_with(THUMB_EXT) && !keep.contains(name_s.as_ref()) {
            if std::fs::remove_file(item.path()).is_ok() {
                removed += 1;
            }
        }
    }
    removed
}

/// Encodes file paths as a Win32 `CF_HDROP` (`DROPFILES` + double-NUL UTF-16 list).
pub(super) fn pack_dropfiles(paths: &[String]) -> Vec<u8> {
    // DROPFILES header: pFiles (u32 = 20), pt.x (i32 = 0), pt.y (i32 = 0), fNC (u32 = 0), fWide (u32 = 1).
    let mut out = Vec::with_capacity(20 + paths.iter().map(|p| (p.len() + 1) * 2).sum::<usize>() + 2);
    out.extend_from_slice(&20u32.to_le_bytes());
    out.extend_from_slice(&0i32.to_le_bytes());
    out.extend_from_slice(&0i32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&1u32.to_le_bytes());
    for p in paths {
        for unit in p.encode_utf16() {
            out.extend_from_slice(&unit.to_le_bytes());
        }
        out.extend_from_slice(&0u16.to_le_bytes());
    }
    out.extend_from_slice(&0u16.to_le_bytes());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thumb_storage_deduplicates_and_prunes_orphans() {
        let dir = std::env::temp_dir().join(format!("winrust-clip-disk-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let a = b"fake-dib-alpha";
        let b = b"fake-dib-beta";
        let (ha, pa, wa1) = save_thumb_dedup(&dir, a).unwrap();
        let (ha2, pa2, wa2) = save_thumb_dedup(&dir, a).unwrap();
        let (hb, pb, wb1) = save_thumb_dedup(&dir, b).unwrap();
        assert_eq!((ha, pa.clone(), wa1), (ha2, pa2, true));
        assert!(!wa2);
        assert!(wb1 && ha != hb);
        assert_eq!(prune_unreferenced_thumbs(&dir, &[ha]), 1);
        assert!(pa.is_file() && !pb.is_file());
        assert_eq!(save_thumb_dedup(&dir, &[]), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn pack_dropfiles_writes_wide_header_and_double_nul() {
        let raw = pack_dropfiles(&[r"C:\a.txt".into(), r"D:\b.png".into()]);
        assert_eq!(u32::from_le_bytes(raw[0..4].try_into().unwrap()), 20);
        assert_eq!(u32::from_le_bytes(raw[16..20].try_into().unwrap()), 1);
        let units: Vec<u16> = raw[20..].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
        assert_eq!(units.last(), Some(&0));
        let decoded = String::from_utf16_lossy(&units[..units.len() - 1]);
        assert_eq!(decoded, "C:\\a.txt\0D:\\b.png\0");
    }

    #[test]
    fn debug_log_creates_appends_and_truncates() {
        let dir = std::env::temp_dir().join(format!("winrust-clip-log-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let p = dir.join("nested").join(DEBUG_LOG);
        append_debug_log(&p, "first");
        append_debug_log(&p, "second");
        let text = std::fs::read_to_string(&p).unwrap();
        assert!(text.contains("first") && text.contains("second"));
        std::fs::write(&p, vec![b'x'; MAX_DEBUG_LOG_BYTES as usize]).unwrap();
        append_debug_log(&p, "after-cap");
        let capped = std::fs::read_to_string(&p).unwrap();
        assert!(capped.contains("after-cap") && capped.len() < 1024);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
