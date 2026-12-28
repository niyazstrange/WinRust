use super::*;

/// Normalizes Windows paths for containment checks: strips `\\?\`, lowercases,
/// collapses duplicate/`.` separators, and resolves `..` without popping past root.
pub(super) fn norm_path(raw: &str) -> String {
    let s = raw.trim().trim_matches('"');
    let s = s.strip_prefix(r"\\?\").unwrap_or(s).to_lowercase().replace('/', "\\");
    let is_unc = s.starts_with(r"\\");
    let mut parts: Vec<&str> = Vec::new();
    for seg in s.split('\\') {
        if seg.is_empty() || seg == "." {
            continue;
        }
        if seg == ".." {
            let min = usize::from(!is_unc && parts.first().is_some_and(|p| p.len() == 2 && p.ends_with(':')));
            if parts.len() > min {
                parts.pop();
            }
            continue;
        }
        parts.push(seg);
    }
    if is_unc { format!(r"\\{}", parts.join("\\")) } else { parts.join("\\") }
}

pub(super) fn is_under_dir(path_norm: &str, dir_norm: &str) -> bool {
    !dir_norm.is_empty() && path_norm.strip_prefix(dir_norm).is_some_and(|r| r.is_empty() || r.starts_with('\\'))
}

pub(super) fn is_winrust_path(path_norm: &str, roots_norm: &[&str]) -> bool {
    roots_norm.iter().any(|root| {
        !root.is_empty()
            && path_norm
                .strip_prefix(root)
                .and_then(|r| r.strip_prefix('\\'))
                .is_some_and(|rest| WINRUST_DIRS.contains(&rest.split('\\').next().unwrap_or("")))
    })
}
