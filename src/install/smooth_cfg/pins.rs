use super::is_key;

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

fn rewrite_bar_pins(text: &str, target: &str, matches: impl Fn(&str) -> bool) -> String {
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
                    let mut seen = false;
                    let next: Vec<String> = items.iter().filter_map(|i| {
                        if matches(i) || i.eq_ignore_ascii_case(target) {
                            return (!std::mem::replace(&mut seen, true)).then(|| target.to_owned());
                        }
                        Some(i.clone())
                    }).collect();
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

const EXPLORER: &str = "Microsoft.Windows.Explorer";

fn installed(item: &str) -> bool {
    let path = item.replace('/', "\\").to_ascii_lowercase();
    path.ends_with(r"\rust-explorer\rust-explorer.exe") || path.ends_with(r"\winrust-files\rs-files.exe")
}

pub(crate) fn retarget_bar_pins_toml(text: &str, explorer_exe: &str) -> String {
    rewrite_bar_pins(text, explorer_exe, |item| {
        let file = item.rsplit(['\\', '/']).next().unwrap_or_default();
        item.eq_ignore_ascii_case(EXPLORER) || file.eq_ignore_ascii_case("explorer.exe")
            || file.eq_ignore_ascii_case("File Explorer.lnk") || installed(item)
    })
}

pub(crate) fn restore_bar_pins_toml(text: &str) -> String {
    rewrite_bar_pins(text, EXPLORER, installed)
}
