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
}
