use super::*;

// Unlike the legacy reader, reject partial lines and ambiguous or stacked positions.
pub(in super::super) fn validate(text: &str) -> io::Result<((i32, i32), Points)> {
    if text.len() as u64 > MAX || !text.ends_with('\n') || text.contains('\0') { return Err(bad()); }
    let mut lines = text.lines();
    let number = |s: &str| s.parse::<i32>().map_err(|_| bad());
    // Native desktop-icons.txt has no header. Accept an optional spacing header from
    // other builds without interpreting it as an icon or changing the native writer.
    let mut grid = (0, 0);
    if text.starts_with("#cell\t") {
        let mut head = lines.next().ok_or_else(bad)?.split('\t').skip(1);
        grid = (number(head.next().ok_or_else(bad)?)?, number(head.next().ok_or_else(bad)?)?);
        if head.next().is_some() || ![grid.0, grid.1].iter().all(|n| (16..=8192).contains(n)) { return Err(bad()); }
    }
    let mut points = Points::new();
    let mut taken = HashSet::new();
    for row in lines {
        let mut fields = row.splitn(3, '\t');
        let p = (number(fields.next().ok_or_else(bad)?)?, number(fields.next().ok_or_else(bad)?)?);
        let name = fields.next().ok_or_else(bad)?;
        if name.is_empty() || name.contains('\r') ||
            p.0.unsigned_abs() > 1_000_000 || p.1.unsigned_abs() > 1_000_000 ||
            !taken.insert(p) || points.insert(name.to_owned(), p).is_some() { return Err(bad()); }
    }
    if points.is_empty() { return Err(bad()); }
    Ok((grid, points))
}
