use super::*;

pub(super) fn encode(p: &Prefs) -> String {
    let mut s = String::from("# desktop-autosort v1\n");
    s.push_str(if p.enabled { "enabled\t1\n" } else { "enabled\t0\n" });
    s.push_str(&format!("rule\t{}\t{}\n", p.rule.col, u8::from(p.rule.asc)));
    s.push_str(if p.manual { "manual\t1\n" } else { "manual\t0\n" });
    let mut pins: Vec<_> = p.pins.iter().collect();
    pins.sort_by(|a, b| a.0.cmp(b.0));
    // px under a word of their own: an older build skips these lines and does not take them for columns and rows
    let word = if p.slots { "pin" } else { "pin-px" };
    for (name, &(x, y)) in pins { s.push_str(&format!("{word}\t{x}\t{y}\t{name}\n")); }
    s
}

pub(super) fn parse(text: &str) -> Prefs {
    let mut p = Prefs::default();
    for line in text.lines() {
        let mut f = line.splitn(4, '\t');
        match f.next() {
            Some("enabled") => p.enabled = f.next() == Some("1"),
            Some("manual") => p.manual = f.next() == Some("1"),
            Some("rule") => {
                let col = f.next().and_then(|s| s.parse::<usize>().ok());
                let asc = f.next() == Some("1");
                if let Some(col) = col.filter(|c| *c < 4) { p.rule = Rule { col, asc }; }
            }
            Some(word @ ("pin" | "pin-px")) => {
                let x = f.next().and_then(|s| s.parse::<i32>().ok());
                let y = f.next().and_then(|s| s.parse::<i32>().ok());
                if let (Some(x), Some(y), Some(name)) = (x, y, f.next()) {
                    if !name.is_empty() { p.pins.insert(name.to_owned(), (x, y)); p.slots = word == "pin"; }
                }
            }
            _ => {}
        }
    }
    p
}
