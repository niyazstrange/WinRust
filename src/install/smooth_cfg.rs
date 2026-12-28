//! Pure TOML helpers for Smooth's `%LOCALAPPDATA%\Smooth\config.toml`.
//! Also a standalone test target (`[[test]] smooth-cfg`).

fn is_key(trimmed: &str, key: &str) -> bool {
    trimmed
        .strip_prefix(key)
        .is_some_and(|rest| rest.starts_with(|c: char| c == '=' || c.is_ascii_whitespace()))
}

fn insert_before_trailing_blanks(out: &mut Vec<String>, line: String) {
    let mut blanks = 0;
    while blanks < out.len() && out[out.len() - 1 - blanks].trim().is_empty() {
        blanks += 1;
    }
    let at = out.len() - blanks;
    out.insert(at, line);
}

/// Ensures `[section]` contains `key = value`, preserving all other sections, keys, and line endings.
pub(crate) fn set_toml_section_bool(text: &str, section: &str, key: &str, value: bool) -> String {
    let eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let header = format!("[{section}]");
    let assignment = format!("{key} = {value}");
    let mut out: Vec<String> = Vec::new();
    let mut in_section = false;
    let mut saw_section = false;
    let mut wrote_key = false;

    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            if in_section && !wrote_key {
                insert_before_trailing_blanks(&mut out, assignment.clone());
                wrote_key = true;
            }
            in_section = trimmed == header;
            if in_section {
                saw_section = true;
            }
            out.push(line.to_string());
            continue;
        }
        if in_section && is_key(trimmed, key) {
            if !wrote_key {
                out.push(assignment.clone());
                wrote_key = true;
            }
            continue;
        }
        out.push(line.to_string());
    }
    if in_section && !wrote_key {
        out.push(assignment.clone());
    }
    if !saw_section {
        let mut head = vec![header, assignment];
        if !out.is_empty() {
            head.push(String::new());
        }
        head.extend(out);
        out = head;
    }
    let mut result = out.join(eol);
    result.push_str(eol);
    result
}

/// Ensures `[general]` contains `updates = false`, preserving all other sections and keys.
pub(crate) fn disable_updates_toml(text: &str) -> String {
    set_toml_section_bool(text, "general", "updates", false)
}

/// Migrate older WinRust installs that turned file search off with WSearch.
/// Without rs.exe, leave the user's Windows Search preference alone.
pub(crate) fn configure_search_toml(text: &str, ntfs_installed: bool) -> String {
    if ntfs_installed {
        set_toml_section_bool(text, "search", "files", true)
    } else {
        text.to_string()
    }
}

/// Verifies `[general]` explicitly contains `updates = false`.
pub(crate) fn has_general_updates_false(text: &str) -> bool {
    let mut in_general = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            in_general = trimmed == "[general]";
            continue;
        }
        if in_general && is_key(trimmed, "updates") {
            let val = trimmed.split_once('=').map(|(_, v)| v.split('#').next().unwrap_or("").trim());
            return val == Some("false");
        }
    }
    false
}

fn toml_escape_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn parse_toml_string_array(rhs: &str) -> Option<Vec<String>> {
    let s = rhs.trim();
    if !s.starts_with('[') || !s.ends_with(']') {
        return None;
    }
    let inner = s[1..s.len() - 1].trim();
    if inner.is_empty() {
        return Some(vec![]);
    }
    let mut items = Vec::new();
    let mut chars = inner.chars().peekable();
    while let Some(&c) = chars.peek() {
        if c.is_ascii_whitespace() || c == ',' {
            chars.next();
            continue;
        }
        let quote = chars.next()?;
        if quote != '"' && quote != '\'' {
            return None;
        }
        let mut item = String::new();
        let mut closed = false;
        while let Some(ch) = chars.next() {
            if quote == '"' && ch == '\\' {
                match chars.next()? {
                    '\\' => item.push('\\'),
                    '"' => item.push('"'),
                    other => {
                        item.push('\\');
                        item.push(other);
                    }
                }
            } else if ch == quote {
                closed = true;
                break;
            } else {
                item.push(ch);
            }
        }
        if !closed {
            return None;
        }
        items.push(item);
    }
    Some(items)
}

fn rewrite_bar_pins(text: &str, mut map_item: impl FnMut(&str) -> String) -> String {
    let eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut out: Vec<String> = Vec::new();
    let mut in_bar = false;
    let mut changed = false;

    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            in_bar = trimmed == "[bar]";
            out.push(line.to_string());
            continue;
        }
        if in_bar && is_key(trimmed, "pins") {
            if let Some((_, rhs)) = trimmed.split_once('=') {
                if let Some(items) = parse_toml_string_array(rhs) {
                    let next: Vec<String> = items.iter().map(|i| map_item(i)).collect();
                    if next != items {
                        changed = true;
                        let rendered: Vec<String> = next.iter().map(|s| toml_escape_str(s)).collect();
                        out.push(format!("pins = [{}]", rendered.join(", ")));
                        continue;
                    }
                }
            }
        }
        out.push(line.to_string());
    }
    if !changed {
        return text.to_string();
    }
    let mut result = out.join(eol);
    result.push_str(eol);
    result
}

/// Replaces `Microsoft.Windows.Explorer` or `explorer.exe` entries in an existing `[bar] pins = [...]` array.
pub(crate) fn retarget_bar_pins_toml(text: &str, explorer_exe: &str) -> String {
    rewrite_bar_pins(text, |item| {
        let low = item.to_ascii_lowercase();
        if low == "microsoft.windows.explorer" || low == "explorer.exe" || low.ends_with("\\explorer.exe") {
            explorer_exe.to_string()
        } else {
            item.to_string()
        }
    })
}

/// Restores `rust-explorer.exe` / `rs-files.exe` entries in `[bar] pins` back to `Microsoft.Windows.Explorer`.
pub(crate) fn restore_bar_pins_toml(text: &str) -> String {
    rewrite_bar_pins(text, |item| {
        let low = item.to_ascii_lowercase();
        if low.ends_with("\\rust-explorer.exe") || low.ends_with("\\rs-files.exe") {
            "Microsoft.Windows.Explorer".to_string()
        } else {
            item.to_string()
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_file_gets_general_updates_false() {
        let got = disable_updates_toml("");
        assert_eq!(got, "[general]\nupdates = false\n");
        assert!(has_general_updates_false(&got));
    }

    #[test]
    fn replaces_updates_true_in_general_and_keeps_other_sections() {
        let src = "[general]\nlanguage = \"en\"\nupdates = true\n\n[bar]\nmagnify = true\nupdates = true\n";
        let got = disable_updates_toml(src);
        assert_eq!(got, "[general]\nlanguage = \"en\"\nupdates = false\n\n[bar]\nmagnify = true\nupdates = true\n");
        assert!(has_general_updates_false(&got));
        assert!(!has_general_updates_false(src));
    }

    #[test]
    fn inserts_updates_false_when_general_lacks_it() {
        let src = "[general]\nlanguage = \"auto\"\n\n[look]\ntint = 0.6\n";
        let got = disable_updates_toml(src);
        assert_eq!(got, "[general]\nlanguage = \"auto\"\nupdates = false\n\n[look]\ntint = 0.6\n");
    }

    #[test]
    fn prepends_general_when_missing() {
        let src = "[bar]\nall_screens = false\n";
        let got = disable_updates_toml(src);
        assert_eq!(got, "[general]\nupdates = false\n\n[bar]\nall_screens = false\n");
    }

    #[test]
    fn ignores_comments_and_similar_keys() {
        let src = "[general]\n# updates = true\nupdates_note = \"keep\"\n";
        let got = disable_updates_toml(src);
        assert_eq!(got, "[general]\n# updates = true\nupdates_note = \"keep\"\nupdates = false\n");
        assert!(has_general_updates_false(&got));
    }

    #[test]
    fn handles_crlf_and_no_trailing_newline() {
        let src = "[general]\r\nupdates = true";
        assert_eq!(disable_updates_toml(src), "[general]\r\nupdates = false\r\n");
    }

    #[test]
    fn ntfs_enables_files_and_preserves_other_settings() {
        let src = "[general]\r\nupdates = false\r\n\r\n[search]\r\nfiles = false\r\nrecent = true\r\n";
        let got = configure_search_toml(src, true);
        assert_eq!(got, src.replace("files = false", "files = true"));
        assert_eq!(configure_search_toml(&got, true), got);
        assert_eq!(configure_search_toml(src, false), src);
    }

    #[test]
    fn ntfs_adds_missing_search_section_only_when_installed() {
        assert_eq!(configure_search_toml("", true), "[search]\nfiles = true\n");
        assert_eq!(configure_search_toml("", false), "");
    }

    #[test]
    fn retargets_and_restores_bar_pins_round_trip() {
        let src = "[general]\nupdates = false\n\n[bar]\npins = [\"Microsoft.Windows.Explorer\", \"Microsoft.Edge\"]\n";
        let rx = r"C:\Program Files\rust-explorer\rust-explorer.exe";
        let targeted = retarget_bar_pins_toml(src, rx);
        assert_eq!(
            targeted,
            "[general]\nupdates = false\n\n[bar]\npins = [\"C:\\\\Program Files\\\\rust-explorer\\\\rust-explorer.exe\", \"Microsoft.Edge\"]\n"
        );
        assert_eq!(restore_bar_pins_toml(&targeted), src);
    }

    #[test]
    fn leaves_config_without_bar_pins_unchanged() {
        let src = "[general]\nupdates = false\n";
        assert_eq!(retarget_bar_pins_toml(src, r"C:\Program Files\rust-explorer\rust-explorer.exe"), src);
    }
}
