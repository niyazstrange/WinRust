#[path = "build/emit.rs"]
mod emit;
use emit::emit_rust;

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

const LANGS: &[(&str, &str)] = &[
    ("en.toml", "En"),
    ("ru.toml", "Ru"),
    ("ja.toml", "Ja"),
    ("pt.toml", "Pt"),
    ("zh.toml", "Zh"),
    ("cs.toml", "Cs"),
    ("es.toml", "Es"),
    ("de.toml", "De"),
    ("fr.toml", "Fr"),
    ("tr.toml", "Tr"),
    ("zh-tw.toml", "ZhTw"),
    ("ko.toml", "Ko"),
    ("uk.toml", "Uk"),
    ("ar.toml", "Ar"),
    ("pl.toml", "Pl"),
];

fn main() {
    let manifest = env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR");
    let locales_dir = Path::new(&manifest).join("..").join("locales");
    println!("cargo:rerun-if-changed={}", locales_dir.display());

    for subdir in list_subdirs(&locales_dir) {
        println!("cargo:rerun-if-changed={}", subdir.display());
    }

    let en = load_lang_catalog(&locales_dir, "en.toml");
    assert!(!en.is_empty(), "canonical en.toml catalog is empty");

    let mut catalogs: Vec<(&str, BTreeMap<String, String>)> = Vec::new();
    for &(file, variant) in LANGS {
        if file == "en.toml" {
            continue;
        }
        let map = load_lang_catalog(&locales_dir, file);
        validate_against_en(file, &en, &map);
        catalogs.push((variant, map));
    }

    let code = emit_rust(&en, &catalogs);
    let out_dir = env::var("OUT_DIR").expect("OUT_DIR");
    fs::write(Path::new(&out_dir).join("locales_gen.rs"), code).expect("write locales_gen.rs");
}

fn list_subdirs(locales_dir: &Path) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Ok(entries) = fs::read_dir(locales_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                dirs.push(path);
            }
        }
    }
    dirs.sort();
    dirs
}

fn load_lang_catalog(locales_dir: &Path, file_name: &str) -> BTreeMap<String, String> {
    let mut files = Vec::new();
    let root = locales_dir.join(file_name);
    if root.is_file() {
        files.push(root);
    }
    for subdir in list_subdirs(locales_dir) {
        let path = subdir.join(file_name);
        if path.is_file() {
            files.push(path);
        }
    }
    let mut merged = BTreeMap::new();
    for path in files {
        println!("cargo:rerun-if-changed={}", path.display());
        for (k, v) in parse_catalog(&path) {
            if merged.insert(k.clone(), v).is_some() {
                panic!("{}: duplicate key '{k}' across locale files", path.display());
            }
        }
    }
    merged
}

fn parse_catalog(path: &Path) -> BTreeMap<String, String> {
    let raw = fs::read_to_string(path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    let text = raw.strip_prefix('\u{feff}').unwrap_or(&raw);
    let mut map = BTreeMap::new();
    for (idx, raw_line) in text.lines().enumerate() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (key, rest) = parse_key(line, path, idx + 1);
        let rest = rest.trim_start();
        let rest = rest
            .strip_prefix('=')
            .unwrap_or_else(|| panic!("{}:{}: expected '=' after key", path.display(), idx + 1))
            .trim_start();
        let val = parse_basic_string(rest, path, idx + 1);
        if map.insert(key.clone(), val).is_some() {
            panic!("{}:{}: duplicate key '{key}'", path.display(), idx + 1);
        }
    }
    map
}

fn parse_key<'a>(line: &'a str, path: &Path, ln: usize) -> (String, &'a str) {
    if let Some(after_q) = line.strip_prefix('"') {
        let (k, rest) = take_quoted(after_q, path, ln);
        assert!(!k.is_empty(), "{}:{ln}: empty key", path.display());
        (k, rest)
    } else {
        let end = line
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-'))
            .unwrap_or(line.len());
        assert!(end > 0, "{}:{ln}: invalid key", path.display());
        (line[..end].to_string(), &line[end..])
    }
}

fn parse_basic_string(s: &str, path: &Path, ln: usize) -> String {
    let after_q = s
        .strip_prefix('"')
        .unwrap_or_else(|| panic!("{}:{ln}: expected quoted string value", path.display()));
    let (val, rest) = take_quoted(after_q, path, ln);
    let tail = rest.trim();
    assert!(
        tail.is_empty() || tail.starts_with('#'),
        "{}:{ln}: unexpected trailing tokens: {tail}",
        path.display()
    );
    val
}

fn take_quoted<'a>(s: &'a str, path: &Path, ln: usize) -> (String, &'a str) {
    let mut out = String::new();
    let mut chars = s.char_indices();
    while let Some((i, c)) = chars.next() {
        match c {
            '"' => return (out, &s[i + 1..]),
            '\\' => {
                let (_, esc) = chars
                    .next()
                    .unwrap_or_else(|| panic!("{}:{ln}: unterminated escape", path.display()));
                match esc {
                    '"' => out.push('"'),
                    '\\' => out.push('\\'),
                    'n' => out.push('\n'),
                    'r' => out.push('\r'),
                    't' => out.push('\t'),
                    'u' => out.push(parse_unicode(&mut chars, 4, path, ln)),
                    'U' => out.push(parse_unicode(&mut chars, 8, path, ln)),
                    other => panic!("{}:{ln}: unsupported escape '\\{other}'", path.display()),
                }
            }
            other => out.push(other),
        }
    }
    panic!("{}:{ln}: unterminated string", path.display());
}

fn parse_unicode(chars: &mut std::str::CharIndices<'_>, digits: usize, path: &Path, ln: usize) -> char {
    let mut hex = String::with_capacity(digits);
    for _ in 0..digits {
        let (_, ch) = chars
            .next()
            .unwrap_or_else(|| panic!("{}:{ln}: short unicode escape", path.display()));
        hex.push(ch);
    }
    let code = u32::from_str_radix(&hex, 16)
        .unwrap_or_else(|_| panic!("{}:{ln}: invalid hex '\\u{hex}'", path.display()));
    char::from_u32(code).unwrap_or_else(|| panic!("{}:{ln}: invalid scalar U+{hex}", path.display()))
}

fn placeholders(s: &str, label: &str) -> (usize, BTreeSet<String>) {
    let bytes = s.as_bytes();
    let mut i = 0;
    let mut positional = 0usize;
    let mut named = BTreeSet::new();
    while i < bytes.len() {
        match bytes[i] {
            b'{' => {
                if i + 1 < bytes.len() && bytes[i + 1] == b'{' {
                    i += 2;
                    continue;
                }
                let start = i + 1;
                let end = s[start..]
                    .find('}')
                    .map(|off| start + off)
                    .unwrap_or_else(|| panic!("{label}: unclosed '{{' in {s:?}"));
                let inner = &s[start..end];
                let name = inner.split(':').next().unwrap_or("");
                if name.is_empty() {
                    positional += 1;
                } else {
                    named.insert(name.to_string());
                }
                i = end + 1;
            }
            b'}' => {
                assert!(
                    i + 1 < bytes.len() && bytes[i + 1] == b'}',
                    "{label}: unmatched '}}' in {s:?}"
                );
                i += 2;
            }
            _ => i += 1,
        }
    }
    (positional, named)
}

fn validate_against_en(file: &str, en: &BTreeMap<String, String>, map: &BTreeMap<String, String>) {
    for (k, v) in map {
        let en_val = en
            .get(k)
            .unwrap_or_else(|| panic!("locales/{file}: unknown key '{k}' not in locales/en.toml"));
        let want = placeholders(en_val, &format!("locales/en.toml:{k}"));
        let got = placeholders(v, &format!("locales/{file}:{k}"));
        assert_eq!(
            got, want,
            "locales/{file}: placeholder mismatch for '{k}' (expected {want:?}, got {got:?})"
        );
    }
}

fn pascal_ident(key: &str) -> String {
    let mut out = String::new();
    for part in key.split(|c: char| !c.is_ascii_alphanumeric()) {
        if part.is_empty() {
            continue;
        }
        let mut chars = part.chars();
        if let Some(first) = chars.next() {
            out.push(first.to_ascii_uppercase());
            out.push_str(chars.as_str());
        }
    }
    assert!(!out.is_empty(), "key '{key}' produced an empty enum variant");
    if out.as_bytes()[0].is_ascii_digit() {
        out.insert(0, 'K');
    }
    out
}
