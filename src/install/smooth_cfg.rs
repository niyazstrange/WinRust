//! Pure TOML helpers for Smooth's `%LOCALAPPDATA%\Smooth\config.toml`.
//! Also a standalone test target (`[[test]] smooth-cfg`).

fn is_key(trimmed: &str, key: &str) -> bool {
    trimmed.split_once('=').is_some_and(|(name, _)| name.trim().trim_matches(['"', '\'']) == key)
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
fn set_key(text: &str, section: &str, key: &str, value: &str, only_missing: bool) -> String {
    let eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let header = format!("[{section}]");
    let assignment = format!("{key} = {value}");
    let mut out: Vec<String> = Vec::new();
    let mut in_section = false;
    let mut saw_section = false;
    let mut wrote_key = false;

    for line in text.lines() {
        let trimmed = line.split('#').next().unwrap_or("").trim();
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
            if only_missing { return text.to_string(); }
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
    set_key(text, "general", "updates", "false", false)
}

/// Migrate older WinRust installs that turned file search off with WSearch.
/// Without rs.exe, leave the user's Windows Search preference alone.
pub(crate) fn configure_search_toml(text: &str, ntfs_installed: bool) -> String {
    if ntfs_installed {
        set_key(text, "search", "files", "true", false)
    } else {
        text.to_string()
    }
}

/// Smooth scales its entire layout (including pill spacing) with general.size.
pub(crate) fn smooth_defaults(text: &str, ntfs_installed: bool) -> String {
    let mut next = configure_search_toml(&disable_updates_toml(text), ntfs_installed);
    for (section, key, value) in [
        ("general", "size", r#""normal""#),
        ("look", "theme", r#""auto""#),
        ("look", "glass", r#""live""#),
        ("look", "tint", "0.68"),
        ("bar", "icon_size", "26.0"),
        ("bar", "magnify", "true"),
        ("bar", "labels", "false"),
    ] {
        let filled = set_key(&next, section, key, value, true);
        // A pre-existing shared tint is a user preference for both modes.
        next = if key == "tint" && filled != next {
            set_key(&filled, "look", "light_tint", "0.24", true)
        } else {
            filled
        };
    }
    next
}

/// Verifies `[general]` explicitly contains `updates = false`.
pub(crate) fn has_general_updates_false(text: &str) -> bool {
    let mut in_general = false;
    for line in text.lines() {
        let trimmed = line.split('#').next().unwrap_or("").trim();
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

#[path = "smooth_cfg/pins.rs"]
mod pins;
pub(crate) use pins::{restore_bar_pins_toml, retarget_bar_pins_toml};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fresh_adaptive_glass_preset() {
        let got = smooth_defaults("", true);
        assert!(got.contains("[general]\nupdates = false\nsize = \"normal\""));
        assert!(got.contains("[look]\ntheme = \"auto\"\nglass = \"live\"\ntint = 0.68\nlight_tint = 0.24"));
        assert!(got.contains("[bar]\nicon_size = 26.0\nmagnify = true\nlabels = false"));
        assert!(got.contains("[search]\nfiles = true"));
        assert_eq!(smooth_defaults(&got, true), got);
    }

    #[test]
    fn compact_install_keeps_its_sizing() {
        let old = "[general]\nsize = 'small'\nupdates = true\n[bar]\nicon_size = 22.0\nsplit_chip = false\n";
        let got = smooth_defaults(old, true);
        assert!(got.contains("size = 'small'\nupdates = false"));
        assert!(got.contains("icon_size = 22.0\nsplit_chip = false"));
        assert!(got.contains("[search]\nfiles = true"));
        assert_eq!(got, smooth_defaults(&got, true));
    }

    #[test]
    fn preserves_custom_visuals_and_fills_missing_keys() {
        let src = "[general]\r\nsize = 'large'\r\nupdates = true\r\n[look] # custom\r\ntheme = 'light'\r\ntint = 0.4\r\n[bar]\r\nicon_size = 30.0\r\nmagnify = false\r\nlabels = true\r\n[search]\r\nfiles = false\r\n";
        let got = smooth_defaults(src, true);
        assert_eq!(got, src.replace("updates = true", "updates = false").replace("files = false", "files = true")
            .replace("[bar]", "glass = \"live\"\r\n[bar]"));
        assert_eq!(smooth_defaults(&got, false), got);
    }

    #[test]
    fn existing_modes_and_light_opacity_win() {
        let got = smooth_defaults("[look]\ntheme = 'dark'\nlight_tint = 0.52\n[bar]\nmagnify = false\n", false);
        assert!(got.contains("theme = 'dark'\nlight_tint = 0.52"));
        assert!(got.contains("magnify = false"));
        assert!(!got.contains("light_tint = 0.24"));
        assert!(!got.contains("[search]"));
    }

    #[test]
    fn upgrades_keep_explicit_backdrop_and_power_choices() {
        for glass in ["solid", "wallpaper", "live"] {
            let look = format!("[look]\nglass = '{glass}'\nsaving = 'always'\ntheme = 'light'\ntint = 0.42\nlight_tint = 0.31\n");
            let got = smooth_defaults(&format!("[general]\nupdates = true\n{look}"), true);
            assert!(got.contains(&look));
            assert!(has_general_updates_false(&got));
            assert!(got.contains("[search]\nfiles = true"));
            assert_eq!(smooth_defaults(&got, true), got);
        }
    }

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
    fn merges_legacy_explorer_aliases_without_reordering_other_pins() {
        let src = r#"[bar]
pins = ['A', 'C:\Windows\EXPLORER.EXE', 'B', 'Microsoft.Windows.Explorer', 'C:\Program Files\rust-explorer\rust-explorer.exe', 'File Explorer.lnk', 'C']
"#;
        let exe = r"C:\Program Files\rust-explorer\rust-explorer.exe";
        let got = retarget_bar_pins_toml(src, exe);
        assert_eq!(got.matches("rust-explorer.exe").count(), 1);
        assert_eq!(retarget_bar_pins_toml(&got, exe), got);
        assert_eq!(restore_bar_pins_toml(&got), "[bar]\npins = [\"A\", \"Microsoft.Windows.Explorer\", \"B\", \"C\"]\n");
    }

    #[test]
    fn leaves_config_without_bar_pins_unchanged() {
        let src = "[general]\nupdates = false\n";
        assert_eq!(retarget_bar_pins_toml(src, r"C:\Program Files\rust-explorer\rust-explorer.exe"), src);
    }
}
