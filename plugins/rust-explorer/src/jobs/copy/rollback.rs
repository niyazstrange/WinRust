use super::*;

/// Removes the copies a cancelled job made at the destination tops, for good, so when in doubt an item stays: a file
/// that does not match its source (someone else's, or changed since), a copy whose source is gone, and a folder that
/// still holds anything.
pub(super) fn rollback(tops: &[(PathBuf, PathBuf)], entries: &[Entry]) {
    let under = Under::new(entries, tops.len());
    for (root, dst) in tops {
        for (src, _, size) in under.of(root).into_iter().map(|i| &entries[i]) {
            let Ok(relative) = src.strip_prefix(root) else { continue };
            let copy = if relative.as_os_str().is_empty() { dst.to_owned() } else { dst.join(relative) };
            undo_copy(src, &copy, size.is_none());
        }
    }
}

/// `remove_file` / `remove_dir` that also takes read-only items.
#[allow(clippy::permissions_set_readonly_false)] // Windows only: it clears the read-only attribute
pub(in super::super) fn remove_entry(p: &Path, dir: bool) -> std::io::Result<()> {
    let remove = || if dir { fs::remove_dir(p) } else { fs::remove_file(p) };
    remove().or_else(|e| {
        if e.kind() != std::io::ErrorKind::PermissionDenied { return Err(e); }
        let mut perm = fs::symlink_metadata(p)?.permissions();
        perm.set_readonly(false);
        fs::set_permissions(p, perm)?;
        remove()
    })
}
