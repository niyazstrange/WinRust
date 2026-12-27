//! Pure TOML helper that disables Smooth's built-in updater in `%LOCALAPPDATA%\Smooth\config.toml`.
//! Also a standalone test target (`[[test]] smooth-cfg`).

fn is_updates_key(trimmed: &str) -> bool {
    trimmed
        .strip_prefix("updates")
        .is_some_and(|rest| rest.starts_with(|c: char| c == '=' || c.is_ascii_whitespace()))
}

/// Ensures `[general]` contains `updates = false`, preserving all other sections and keys.
pub(crate) fn disable_updates_toml(text: &str) -> String {
    let eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut out: Vec<String> = Vec::new();
    let mut in_general = false;
    let mut saw_general = false;
    let mut wrote_updates = false;

    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            if in_general && !wrote_updates {
                let mut blanks = 0;
                while blanks < out.len() && out[out.len() - 1 - blanks].trim().is_empty() {
                    blanks += 1;
                }
                let at = out.len() - blanks;
                out.insert(at, "updates = false".to_string());
                wrote_updates = true;
            }
            in_general = trimmed == "[general]";
            if in_general {
                saw_general = true;
            }
            out.push(line.to_string());
            continue;
        }
        if in_general && is_updates_key(trimmed) {
            if !wrote_updates {
                out.push("updates = false".to_string());
                wrote_updates = true;
            }
            continue;
        }
        out.push(line.to_string());
    }
    if in_general && !wrote_updates {
        out.push("updates = false".to_string());
    }
    if !saw_general {
        let mut head = vec!["[general]".to_string(), "updates = false".to_string()];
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_file_gets_general_updates_false() {
        assert_eq!(disable_updates_toml(""), "[general]\nupdates = false\n");
    }

    #[test]
    fn replaces_updates_true_in_general_and_keeps_other_sections() {
        let src = "[general]\nlanguage = \"en\"\nupdates = true\n\n[bar]\nmagnify = true\nupdates = true\n";
        let got = disable_updates_toml(src);
        assert_eq!(got, "[general]\nlanguage = \"en\"\nupdates = false\n\n[bar]\nmagnify = true\nupdates = true\n");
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
    }

    #[test]
    fn handles_crlf_and_no_trailing_newline() {
        let src = "[general]\r\nupdates = true";
        assert_eq!(disable_updates_toml(src), "[general]\r\nupdates = false\r\n");
    }
}
