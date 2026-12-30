use super::*;

/// The strip above the page: its title and, under it, what the page is about (the names of its sections).
pub(super) unsafe fn paint_header(mem: HDC, a: &App, t: &Theme, cw: i32, app_search: bool, ink: &mut Ink) {
    let p = |v: i32| v * a.dpi / 96;
    let rd = |v: i32| if t.square { 0 } else { p(v) };
    let (mut l, r) = col(cw, a.dpi);
    let mut right = r;
    let Some(pg) = a.pages.get(a.page) else { return };
    unsafe {
        if show_back(a) {
            let (b, lit) = (back_rect(cw, a.dpi), fx::FX.with_borrow_mut(|f| f.back()));
            glass::with_canvas(mem, |g| glass::field(g, b, t, rd(36), lit));
            ink.icon(13.0, "\u{E72B}", b, t.fg, DT_CENTER);
            l = b.right + p(12);
        }
        if !a.home && a.page == APPS_PAGE && app_search {
            let (box_r, ed) = search_rect(cw, a.dpi);
            right = box_r.left - p(12);
            glass::with_canvas(mem, |g| {
                glass::field(g, box_r, t, rd(16), 0.0);
                glass::fill_rounded_on(g, inset(box_r, 1), t.card, 1.0, rd(16) - 2); // the solid colour of the edit control in it
            });
            ink.icon(14.0, "\u{E721}", RECT { right: ed.left, ..box_r }, t.dim, DT_CENTER);
        }
        let (name, sub) = if a.home {
            (overview::title().to_string(), overview::subtitle())
        } else if a.page == SECURITY_PAGE && security::is_home() {
            (pg.title.clone(), security::subtitle().to_string())
        } else if a.page == TOPBAR_PAGE && topbar_opts::is_home() {
            (pg.title.clone(), topbar_opts::subtitle().to_string())
        } else {
            let name = match a.page {
                SECURITY_PAGE => security::page_title(),
                TOPBAR_PAGE => topbar_opts::page_title(),
                _ => pg.title.clone(),
            };
            let heads: Vec<&str> = pg.rows.iter().filter_map(|r| if let Row::Header(s) = r { Some(s.as_str()) } else { None }).filter(|s| *s != pg.title && *s != name).collect();
            (name, heads.join(" • "))
        };
        if t.themed && winrust_common::style::atmos::config().scenery && (a.home || a.page != APPS_PAGE) {
            let title_width = text_width(mem, a.fonts[1], &name);
            if let Some(art) = landscape(cw, a.dpi, l, right, title_width) {
                winrust_common::style::atmos::scene(mem, art.left, art.top, art.right - art.left, art.bottom - art.top);
                right = right.min(art.left - p(12));
            }
        }
        // the title ends before the caption buttons, the line under it runs below them
        ink.bold(25.0, &name, RECT { left: l, top: p(18), right: right.min(chrome::title_right(cw, a.dpi)), bottom: p(56) }, t.fg, DT_LEFT);
        ink.body(13.5, &sub, RECT { left: l, top: p(56), right, bottom: p(78) }, t.dim, DT_LEFT);
    }
}
