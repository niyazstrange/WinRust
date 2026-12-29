use super::*;

impl Win {
    // ---------- lugar ----------

    pub(super) fn layout(&mut self) {
        let mut y = 8.0;
        let width = self.w - 2.0 * EDGE;
        for i in &mut self.items {
            i.y = y;
            i.h = match i.kind {
                Kind::Head => 28.0 + if i.name.is_empty() { 0.0 } else { 27.0 },
                Kind::Note => 8.0 + self.g.text(i.name, &self.font, 14.0, false, Some(19.0), width, 30.0).map_or(19.0, |t| t.rows() * 19.0),
                Kind::Push(_) => 44.0,
                Kind::Dots => 34.0,
                _ => 40.0,
            };
            y += i.h;
        }
        self.total = y + EDGE;
        self.scroll = self.scroll.clamp(0.0, (self.total - self.h).max(0.0));
    }

    /// Retangulo do controle da linha: x, y, largura, altura.
    pub(super) fn control(&self, i: usize) -> (f64, f64, f64, f64) {
        let it = &self.items[i];
        let y = it.y - self.scroll + it.h - 32.0;
        if matches!(it.kind, Kind::Push(_)) { (EDGE, y, self.w - 2.0 * EDGE, 32.0) } else { (LEFT, y, self.w - EDGE - LEFT, 32.0) }
    }
    /// Trilho do numero, sem o texto da porcentagem.
    pub(super) fn rail(&self, i: usize) -> (f64, f64) { let (x, _, w, _) = self.control(i); (x + 10.0, w - 20.0 - 52.0) }
    pub(super) fn list_rect(&self, i: usize, n: usize) -> (f64, f64, f64, f64) {
        let (x, y, w, h) = self.control(i);
        let high = n as f64 * 32.0 + 8.0;
        (x, if y + h + high > self.h && y > high { y - high - 2.0 } else { y + h + 2.0 }, w, high)
    }
    pub(super) fn at(&self, p: (f64, f64)) -> Option<usize> {
        (0..self.items.len()).find(|i| { let (x, y, w, h) = self.control(*i); !matches!(self.items[*i].kind, Kind::Head | Kind::Note) && p.0 >= x && p.0 < x + w && p.1 >= y && p.1 < y + h })
    }

    // ---------- desenho ----------

    pub(super) fn draw(&self, s: &Surface) {
        let (dark, a, g) = (self.dark, self.accent, &self.g);
        let (bg, ink) = if dark { (Rgb(32, 32, 32), WHITE) } else { (Rgb(243, 243, 243), Rgb(27, 27, 27)) };
        let (box_, list_bg) = if dark { (Rgb(45, 45, 45), Rgb(44, 44, 44)) } else { (Rgb(253, 253, 253), Rgb(249, 249, 249)) };
        let word = |s: &str, x: f64, y: f64, a: f64, max: f64| { let t = g.text(s, &self.font, 14.0, false, None, max, 1.0); let h = t.as_ref().map_or(19.0, |t| t.height()); g.write(&t, x, y - h / 2.0, ink, a, false); t.map_or(0.0, |t| t.width.min(max)) };
        let _ = g.paint(s, self.scale, |g| {
            g.rect(rc(0.0, 0.0, self.w + 1.0, self.h + 1.0), 0.0, bg, 1.0);
            let hot = if self.drop.is_none() { self.at(self.over) } else { None };
            for (i, it) in self.items.iter().enumerate() {
                let top = it.y - self.scroll;
                if top > self.h || top + it.h < 0.0 { continue }
                let (x, y, w, h) = self.control(i);
                let (mid, over) = (y + h / 2.0, hot == Some(i));
                let field = |x: f64, w: f64| { g.rect(rc(x, y, w, h), 4.0, box_, if over { 0.8 } else { 1.0 }); g.border(rc(x, y, w, h), 4.0, ink, 0.12) };
                let name = |g: &Gfx| { let t = g.text(it.name, &self.font, 14.0, false, Some(18.0), LEFT - EDGE - 8.0, 2.0); let rows = t.as_ref().map_or(1.0, |t| t.rows().min(2.0)); g.write(&t, EDGE, mid - rows * 9.0, ink, 1.0, false) };
                let tick = |on: bool| {
                    let r = rc(x, mid - 10.0, 20.0, 20.0);
                    if on { g.rect(r, 4.0, a, 1.0); g.shape(&self.check, x + 5.0, mid - 3.5, 1.0, if dark { Rgb(0, 0, 0) } else { WHITE }, 1.0, Some(1.5)) } else { g.rect(r, 4.0, box_, 1.0); g.border(r, 4.0, ink, 0.5) }
                };
                match &it.kind {
                    Kind::Head => g.write(&g.text(it.name, &self.font, 17.0, true, None, self.w, 1.0), EDGE, top + 28.0, ink, 1.0, false),
                    Kind::Note => g.write(&g.text(it.name, &self.font, 14.0, false, Some(19.0), self.w - 2.0 * EDGE, 30.0), EDGE, top + 8.0, ink, 0.7, false),
                    Kind::Choice(key, list) => { name(g); field(x, w); word(list[self.index(key, list)].0, x + 11.0, mid, 1.0, w - 44.0); g.shape(&self.arrow, x + w - 22.0, mid - 2.0, 1.0, ink, 0.7, Some(1.2)) }
                    Kind::Num(key, n, min, max) => {
                        name(g);
                        let v = self.number(key, *n, *min, *max);
                        let (rx, rw) = self.rail(i);
                        let at = rx + rw * (v - min) as f64 / (max - min) as f64;
                        g.rect(rc(rx - 10.0, mid - 2.0, rw + 20.0, 4.0), 2.0, ink, 0.45);
                        g.rect(rc(rx - 10.0, mid - 2.0, at - rx + 10.0, 4.0), 2.0, a, 1.0);
                        g.rect(rc(at - 10.0, mid - 10.0, 20.0, 20.0), 10.0, if dark { Rgb(69, 69, 69) } else { WHITE }, 1.0);
                        g.border(rc(at - 10.0, mid - 10.0, 20.0, 20.0), 10.0, ink, 0.12);
                        let r = if over || self.drag == Some(i) { 7.0 } else { 6.0 };
                        g.rect(rc(at - r, mid - r, 2.0 * r, 2.0 * r), r, a, 1.0);
                        let t = g.text(&format!("{v}%"), &self.font, 14.0, false, None, 60.0, 1.0);
                        if let Some(l) = &t { g.write(&t, x + w - l.width, mid - l.height() / 2.0, ink, 0.7, true) }
                    }
                    Kind::Switch(key) => { name(g); tick(self.text(key) != "nao") }
                    Kind::Auto => { name(g); tick(self.text("fundo_cor").is_empty()); word(t("From the album art", "A cor da capa"), x + 28.0, mid, 1.0, w); }
                    Kind::Dots => for (n, c) in COLORS.iter().enumerate() {
                        let cx = x + 12.0 + n as f64 * w / 8.0;
                        if self.text("fundo_cor").eq_ignore_ascii_case(c) { g.rect(rc(cx - 12.0, mid - 12.0, 24.0, 24.0), 12.0, ink, 1.0) }
                        g.rect(rc(cx - 9.0, mid - 9.0, 18.0, 18.0), 9.0, hex(c).unwrap_or(ink), 1.0);
                    },
                    Kind::Write(key, _) => {
                        name(g);
                        field(x, w);
                        let s = self.text(key);
                        let s = if *key == "fundo_cor" && !s.is_empty() && !s.starts_with('#') { format!("#{s}") } else { s };
                        let full = g.text(&s, &self.font, 14.0, false, None, 1e4, 1.0);
                        let wide = full.as_ref().map_or(0.0, |t| t.width);
                        let shift = (wide - (w - 24.0)).max(0.0);
                        g.clip(rc(x + 8.0, y, w - 16.0, h), || { if let Some(l) = &full { g.write(&full, x + 11.0 - shift, mid - l.height() / 2.0, ink, 1.0, true) } });
                        if self.focus == Some(i) { g.rect(rc(x + 11.5 + wide - shift, mid - 9.0, 1.0, 18.0), 0.0, ink, 1.0); g.rect(rc(x + 1.0, y + h - 2.0, w - 2.0, 2.0), 1.0, a, 1.0) }
                    }
                    Kind::Push(_) => { field(x, w); let t = g.text(it.name, &self.font, 14.0, false, None, w, 1.0); if let Some(l) = &t { g.write(&t, x + (w - l.width) / 2.0, mid - l.height() / 2.0, ink, 1.0, true) } }
                }
                if self.keys && self.focus == Some(i) { g.line(rc(x - 3.0, y - 3.0, w + 6.0, h + 6.0), 6.0, g.linear(pt(0.0, 0.0), pt(1.0, 0.0), &[(0.0, ink, 1.0)]), 2.0) }
            }
            if self.total > self.h {
                let (y, h) = self.thumb();
                let wide = if self.over.0 > self.w - 14.0 || self.bar.is_some() { 6.0 } else { 2.0 };
                g.rect(rc(self.w - 4.0 - wide, y, wide, h), wide / 2.0, ink, 0.45);
            }
            if let Some((i, n)) = self.drop && let Kind::Choice(key, list) = &self.items[i].kind {
                let (x, y, w, h) = self.list_rect(i, list.len());
                g.rect(rc(x, y, w, h), 8.0, list_bg, 1.0);
                g.border(rc(x, y, w, h), 8.0, ink, 0.2);
                let now = self.index(key, list);
                for (j, l) in list.iter().enumerate() {
                    let top = y + 4.0 + j as f64 * 32.0;
                    if j == n { g.rect(rc(x + 4.0, top + 1.0, w - 8.0, 30.0), 4.0, ink, 0.08) }
                    if j == now { g.rect(rc(x + 4.0, top + 8.0, 3.0, 16.0), 1.5, a, 1.0) }
                    word(l.0, x + 15.0, top + 16.0, 1.0, w - 24.0);
                }
            }
        });
    }

    pub(super) fn thumb(&self) -> (f64, f64) { let h = (self.h * self.h / self.total).max(30.0); (self.scroll / (self.total - self.h).max(1.0) * (self.h - h), h) }
}
