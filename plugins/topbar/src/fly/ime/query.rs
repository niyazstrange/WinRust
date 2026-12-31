use super::*;

pub(in super::super) fn query_key(key: u16, shift: bool) -> bool {
    QUERY.with_borrow_mut(|q| {
        let i = query_caret(q);
        let selected = selection(q);
        let next = match key {
            VK_LEFT => if !shift { selected.map_or_else(|| previous_boundary(q, i), |(start, _)| start) } else { previous_boundary(q, i) },
            VK_RIGHT => if !shift { selected.map_or_else(|| next_boundary(q, i), |(_, end)| end) } else { next_boundary(q, i) },
            VK_HOME => 0,
            VK_END => q.len(),
            VK_DELETE => {
                let (start, end) = selected.unwrap_or_else(|| (i, next_boundary(q, i)));
                clear_selection();
                q.replace_range(start..end, "");
                set_query_caret(q, start);
                return start != end;
            }
            _ => return false,
        };
        if shift {
            let anchor = if SELALL.replace(false) { 0 } else { QUERY_ANCHOR.get().unwrap_or(i) };
            QUERY_ANCHOR.set((anchor != next).then_some(anchor));
        } else {
            clear_selection();
        }
        set_query_caret(q, next);
        false
    })
}

pub(in super::super) fn query_char(c: u32) -> bool {
    QUERY.with_borrow_mut(|q| {
        if c == 1 {
            clear_selection();
            SELALL.set(!q.is_empty()); // Ctrl+A
            set_query_caret(q, q.len());
            return false;
        }
        if matches!(c, 8 | 127) {
            let (start, end) = selection(q).unwrap_or_else(|| {
                let end = query_caret(q);
                let start = if c == 127 {
                    let prefix = q[..end].trim_end();
                    prefix.rfind(' ').map_or(0, |i| i + 1)
                } else {
                    previous_boundary(q, end)
                };
                (start, end)
            });
            clear_selection();
            q.replace_range(start..end, "");
            set_query_caret(q, start);
            return start != end;
        }
        if let Some(ch) = char::from_u32(c).filter(|_| c >= 32) {
            insert(q, ch.encode_utf8(&mut [0; 4]));
            return true;
        }
        false
    })
}
