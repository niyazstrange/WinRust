use super::*;

impl Widget {
    pub fn place(&mut self, app: &mut App) {
        let bar = if self.shown && self.allowed() && !app.hidden { bars::get(self.index) } else { None };
        let show = if self.shown { bar.is_some_and(|b| b.usable) } else { self.visible && self.root.now() > 0.01 };
        if !show {
            app.close_card(self.index);
            if self.visible { unsafe { let _ = ShowWindow(self.hwnd, SW_HIDE); } }
            self.visible = false;
            if !self.shown { self.surface = None; self.cover = None } // escondido, nao guarda imagem
            return;
        }
        if let Some(bar) = bar {
            // a janela tem exatamente a altura da barra: nada consegue aparecer fora dela
            let s = bar.scale;
            if s != self.scale { self.cover = None; self.fit.clear() }
            (self.scale, self.top) = (s, bar.top);
            // No dock Oxid (barra curta e flutuante) o widget nao cabe dentro dela sem tapar icones: flutua por cima.
            let oxid = bars::oxid(&bar) && !bar.top;
            if oxid {
                self.h = (40.0 * s).round() as i32;
            } else {
                self.h = bar.rect.bottom - bar.rect.top;
            }
            (self.w, self.h) = ((WIDE * s) as i32, self.h);
            let small = (self.h as f64 / s - 6.0).clamp(18.0, 56.0); // 3 px livres em cima e embaixo, como os botoes da barra
            if small != self.small {
                self.small = small;
                self.cover = None;
                self.fit_width(app);
                self.pill = Anim::at(if self.expanded { self.wide } else { small });
            }
            if !self.dragging {
                let max = (bar.rect.right - self.w).max(bar.rect.left);
                self.x = (self.group.unwrap_or(bar.tray) - self.offset.unwrap_or((6.0 * s) as i32) - self.w).clamp(bar.rect.left, max);
                if oxid {
                    self.y = bar.rect.top - self.h - (4.0 * s) as i32;
                } else {
                    self.y = bar.rect.top;
                }
            }
        }
        if self.surface.as_ref().is_none_or(|f| (f.w, f.h) != (self.w, self.h)) { self.surface = Surface::new(self.w, self.h).ok() }
        if !self.visible {
            self.visible = true;
            self.draw(app);
            unsafe { let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE); }
        }
        if let Some(bar) = bar { bars::keep_above(self.hwnd, bar.hwnd) }
    }

    /// Tamanho da pilula conforme o titulo, o modo compacto e o espaco livre na barra.
    pub fn fit_width(&mut self, app: &App) {
        // com o fundo 3D, ele aparece atraves da barra e parece um monte de icones: a medida do espaco nao vale.
        // la o player grande ja esta na tela, entao aqui fica o compacto, nunca so a capa
        let wall = self.index == 0 && Motion::load() != Motion::Off;
        let want_compact = (settings::compact() || wall) && !self.over;
        let key = format!("{}|{}|{}|{}|{}|{want_compact}|{wall}|{:.0}", app.m.track, self.small, app.glass, app.font, self.scale, self.room);
        if key == self.fit { return }
        self.fit = key;
        let g = &app.gfx;
        let end = if app.glass { 8.0 } else { 2.0 };
        let (rest, compact) = (self.small + 5.0 + 8.0 + 62.0 + end, self.small + 4.0 + 62.0 + end);
        let width = |s: &str, size, bold| g.text(s, &app.font, size, bold, None, 100.0, 1.0).map_or(0.0, |t| t.width);
        let mut want = width(&app.m.title, 11.5, true);
        if self.small >= 28.0 { want = want.max(width(&app.m.artist, 10.0, false)) }
        let mut text = (want + 1.0).clamp(50.0, WIDE - rest);
        if rest + text > self.room { text = (self.room - rest).max(50.0) } // primeiro encurta o texto
        self.level = if !want_compact && rest + text <= self.room { Level::Full } else if wall || compact <= self.room { Level::Compact } else { Level::Disc };
        self.text_w = text;
        self.title = g.text(&app.m.title, &app.font, 11.5, true, Some(13.0), text, 1.0);
        self.artist = g.text(&app.m.artist, &app.font, 10.0, false, Some(12.0), text, 1.0);
        self.wide = match self.level { Level::Full => rest + text, Level::Compact => compact, Level::Disc => self.small };
        let full = if self.level == Level::Full { 1.0 } else { 0.0 };
        self.texts.go(full, 200, 0);
        self.line_a.go(full, 200, 0);
        self.slide = Instant::now();
        if self.expanded { self.pill.go(self.wide, 300, 0); self.show_controls(self.controls) }
    }

    pub fn show_volume(&mut self, app: &App, v: Option<f32>) {
        self.toasts += 1;
        let full = self.level == Level::Full;
        let s = match v { None if full => t("No audio", "Sem áudio").into(), None => "–".into(), Some(v) => format!("{}{:.0}%", if full { "Volume " } else { "" }, v * 100.0) };
        self.toast = app.gfx.text(&s, &app.font, 11.5, true, None, 200.0, 1.0);
        self.texts.go(0.0, 80, 0);
        if !full { self.right.go(0.0, 80, 0) }
        self.toast_a.go(1.0, 80, 0);
        self.after(1300, Later::Toast(self.toasts));
    }

    pub fn restyle(&mut self, app: &App) { self.cover = None; self.fit.clear(); self.fit_width(app) }

    // ---------- desenho ----------

    pub(super) fn draw(&mut self, app: &App) {
        let Some(surface) = &self.surface else { return };
        let (h, s, glass, th) = (self.small, self.scale, app.glass, &app.theme);
        let px = |v: f64| (v * s).round() / s;
        let pic = if glass { h - 7.0 } else { h - 6.0 };
        if self.cover.is_none() && let Some(c) = &app.m.cover { self.cover = app.gfx.bitmap(&c.small((pic * s).round() as usize)) }
        let (wide, y) = (px(self.pill.now()), px((self.h as f64 / s - h) / 2.0));
        let x = WIDE - wide;
        let round = if glass { h / 2.0 } else if th.square { 0.0 } else { 8.0 };
        let info = self.info.now();
        let _ = app.gfx.paint(surface, s, |g| g.clip(rc(x, y, wide, h), || {
            // quase transparente, so para o mouse contar em toda a pilula
            g.rect(rc(x, y, wide, h), 0.0, Rgb(0, 0, 0), 1.01 / 255.0);
            if glass { g.glass(rc(x, y, wide, h), round) } else { g.rect(rc(x, y, wide, h), round, th.hover, self.fill.now()) }

            let bottom = if h >= 28.0 { 3.0 } else { 2.0 } + if glass { 1.0 } else { 0.0 };
            let tx = x + h + 5.0;
            let two = h >= 28.0;
            let ty = px(y + (h - bottom - if two { 25.0 } else { 13.0 }) / 2.0);
            let ta = info * self.texts.now();
            for (text, top, line, color) in [(&self.title, ty, 13.0, th.text), (&self.artist, ty + 13.0, 12.0, th.dim)] {
                if line == 12.0 && !two { continue }
                let extra = text.as_ref().map_or(0.0, |t| t.width - self.text_w);
                let sliding = self.hover && extra > 1.0;
                let dx = if sliding { slide(self.slide.elapsed().as_secs_f64(), extra) } else { 0.0 };
                g.clip(rc(tx, top, self.text_w, line), || g.write(text, tx - dx, top, color, ta, sliding));
            }
            if let Some(t) = &self.toast { g.write(&self.toast, tx, px(y + (h - bottom - t.height()) / 2.0), th.text, info * self.toast_a.now(), false) }

            if self.level != Level::Disc {
                let end = if glass { 8.0 } else { 2.0 };
                let (rx, mid) = (x + self.wide - end - 62.0, y + (h - 2.0) / 2.0);
                let ra = info * self.right.now();
                let time = app.started.elapsed().as_secs_f64();
                if self.eq.now() > 0.0 {
                    for i in 0..11 {
                        let f = i as f64;
                        let wave = (time * (4.0 + (i % 4) as f64) + f * 1.7).sin().abs();
                        let bar = if app.m.playing { 2.0 + (h - 14.0) * (1.0 - (f - 5.0).abs() / 7.0) * wave } else { 2.0 };
                        g.rect(rc(rx + 31.0 - 24.2 + f * 4.4 + 1.2, mid - bar / 2.0, 2.0, bar), 0.0, app.accent, ra * self.eq.now() * if i % 3 == 1 { 1.0 } else { 0.7 });
                    }
                }
                for (i, hit) in [Hit::Prev, Hit::Play, Hit::Next].into_iter().enumerate() {
                    app.button(g, hit, self.hot == hit, rx + 1.0 + 20.0 * i as f64 + 10.0, mid, ra * self.controls_a.now());
                }
            }

            let (lh, lw) = (self.line_h.now(), self.wide - (h + 5.0) - if glass { h / 2.0 } else { 6.0 });
            let ly = y + h - if glass { 3.0 } else { 1.0 } - lh;
            let la = info * self.line_a.now();
            g.rect(rc(tx, ly, lw, lh), 0.0, th.text, la * 0.16);
            g.rect(rc(tx, ly, lw * app.m.part(), lh), 0.0, app.accent, la);

            if glass && let Some(r) = &app.ring {
                let c = pt(x + h / 2.0, y + h / 2.0);
                let turn = if app.m.playing { app.started.elapsed().as_secs_f32() * 60.0 % 360.0 } else { 0.0 };
                g.moved(Matrix3x2::rotation_around(turn, c), || g.picture(r, rc(x + 1.0, y + 1.0, h - 2.0, h - 2.0), 0.0, 1.0));
            }
            let ca = self.cover_a.now();
            app.logo(g, x + h / 2.0, y + h / 2.0, if glass { h * 0.5 } else { h * 0.62 }, 1.0 - ca);
            if let Some(b) = &self.cover {
                let c = px((h - pic) / 2.0);
                g.picture(b, rc(x + c, y + c, pic, pic), if glass { h } else if th.square { 0.0 } else { 4.0 }, ca);
            }
        }));
        surface.show(self.hwnd, self.x, self.y, self.root.now());
    }

    /// Lugar da pilula na tela, em pixels, para o cartao e o menu; true quando a barra fica no topo.
    pub fn pill_rect(&self) -> (RECT, f64, bool) {
        let s = self.scale;
        let (w, h) = ((self.pill.now() * s) as i32, (self.small * s) as i32);
        let top = self.y + (self.h - h) / 2;
        (RECT { left: self.x + self.w - w, top, right: self.x + self.w, bottom: top + h }, s, self.top)
    }

    // ---------- mouse ----------

    pub(super) fn hit(&self, app: &App, x: i32, y: i32) -> Hit {
        let (x, y) = (x as f64 / self.scale - (WIDE - self.pill.now()), y as f64 / self.scale - (self.h as f64 / self.scale - self.small) / 2.0);
        let h = self.small;
        if x < 0.0 || y < -3.0 || y > h + 3.0 { return Hit::None }
        if self.level == Level::Full && self.expanded {
            if y >= h - if app.glass { 10.0 } else { 8.0 } && x >= h + 5.0 && x <= self.wide - if app.glass { h / 2.0 } else { 6.0 } { return Hit::Seek }
            let rx = self.wide - if app.glass { 8.0 } else { 2.0 } - 61.0;
            if self.controls && x >= rx && x < rx + 60.0 { return [Hit::Prev, Hit::Play, Hit::Next][((x - rx) / 20.0) as usize] }
        }
        if x < h { Hit::Disc } else { Hit::Body }
    }

    pub fn mouse_move(&mut self, app: &mut App, x: i32, y: i32) {
        if let Some((Hit::Body | Hit::Disc, dx, start)) = self.down {
            let to = self.x + x - dx;
            if !self.dragging && (to - start).abs() < 5 { return }
            self.dragging = true;
            app.close_card(self.index);
            self.x = to;
            return;
        }
        if !self.hover {
            self.hover = true;
            self.fill.go(1.0, 120, 0);
            self.slide = Instant::now();
            self.set_over(app, true);
        }
        let hit = self.hit(app, x, y);
        if hit != self.hot {
            self.line_h.go(if hit == Hit::Seek { 4.0 } else { 2.0 }, 120, 0);
            self.hot = hit;
        }
        unsafe { SetCursor(LoadCursorW(None, if matches!(hit, Hit::Seek | Hit::Disc) { IDC_HAND } else { IDC_ARROW }).ok()); }
    }

    pub fn mouse_leave(&mut self, app: &mut App) {
        if self.down.is_some() { return }
        self.hover = false;
        self.hot = Hit::None;
        self.fill.go(0.0, 180, 0);
        self.line_h.go(2.0, 150, 0);
        let on = app.card_hover();
        self.set_over(app, on);
    }

    /// Mouse no widget ou no cartao. A saida espera um pouco, para dar tempo de ir de um ao outro.
    pub fn set_over(&mut self, app: &mut App, on: bool) {
        self.leave += 1;
        if on == self.over && (!on || app.card_of(self.index)) { return }
        if !on { return self.after(350, Later::Left(self.leave)) }
        self.over = true;
        if !self.expanded { return }
        self.fit_width(app);
        self.show_controls(true);
        self.after(450, Later::Card(self.leave));
    }

    pub fn mouse_down(&mut self, app: &App, x: i32, y: i32) {
        let hit = self.hit(app, x, y);
        self.down = Some((hit, x, self.x));
        if hit == Hit::Seek {
            let lx = x as f64 / self.scale - (WIDE - self.pill.now()) - self.small - 5.0;
            media::send(Do::Seek(lx / (self.wide - self.small - 5.0 - if app.glass { self.small / 2.0 } else { 6.0 })));
        }
    }

    pub fn mouse_up(&mut self, app: &mut App, x: i32, y: i32) {
        let Some((hit, ..)) = self.down.take() else { return };
        if self.dragging {
            self.dragging = false;
            if let Some(b) = bars::get(self.index) { self.set_offset(Some(self.group.unwrap_or(b.tray) - self.x - self.w)) }
            return self.place(app);
        }
        if hit != self.hit(app, x, y) { return }
        match hit { Hit::Body | Hit::Disc => app.open_player(), _ => press(hit) }
    }

    pub fn set_offset(&mut self, v: Option<i32>) { self.offset = v; settings::set_offset(self.index, v) }
}
