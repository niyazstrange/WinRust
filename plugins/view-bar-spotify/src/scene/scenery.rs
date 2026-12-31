use super::*;

impl Scene {
    // ---------- fundo ----------

    pub(super) fn scenery(&mut self, gpu: &Gpu) {
        let o = self.o.clone().expect("design");
        let wide = self.w as u32;
        let img = match o.scenery {
            Scenery::Image => Pic::file(&o.file, wide),
            // como o WinRust: destaque do Windows, slides ou arquivo apagado
            Scenery::Original => reg(w!("Control Panel\\Desktop"), w!("WallPaper")).and_then(|f| Pic::file(&f, wide)).or_else(|| Pic::file(&format!("{}\\Microsoft\\Windows\\Themes\\TranscodedWallpaper", std::env::var("APPDATA").unwrap_or_default()), wide)),
            Scenery::Cover => self.m.cover.as_ref().map(|c| c.small(64).blur()),
            Scenery::Land => None,
        };
        let img = match img { Some(i) if o.blur > 0 && matches!(o.scenery, Scenery::Image | Scenery::Original) => Some(i.wide((640.0 - 5.6 * o.blur as f64) as usize).blur()), i => i };
        let (w, h) = (self.w, self.h);
        self.mode = match (&img, o.scenery) {
            (Some(_), Scenery::Cover) => Mode::Liquid,
            (Some(_), _) => Mode::Picture,
            (None, Scenery::Original) => Mode::Solid,
            _ if o.fx != TitleFx::Off => Mode::Smoke,
            _ => Mode::Land,
        };
        self.image = img.and_then(|i| {
            let fit = if o.scenery == Scenery::Image { o.fit } else { Fit::Fill };
            let (iw, ih) = (i.w as f64, i.h as f64);
            let k = match fit { Fit::Fill => (w * 1.04 / iw).max(h * 1.04 / ih), Fit::Real if o.blur == 0 => 1.0, _ => (w / iw).min(h / ih) }; // sobra para o movimento nao mostrar a borda
            Some((gpu.picture(&i).ok()?, (w - iw * k) / 2.0, (h - ih * k) / 2.0, iw * k, ih * k))
        });
        // sem imagem, o Windows usa uma cor lisa
        let rgb: Vec<u8> = reg(w!("Control Panel\\Colors"), w!("Background")).unwrap_or_default().split(' ').filter_map(|v| v.parse().ok()).collect();
        if let [r, g, b] = rgb[..] { self.solid = Rgb(r, g, b) }
        (self.land, self.sky) = (vec![], None);
        self.dirty.any = true;
    }

    pub(super) fn paint_land(&mut self, gpu: &Gpu) -> Result<()> {
        let s = (self.w / 1600.0).max(self.h / 900.0) * 1.1;
        if self.sky.is_none() {
            self.sky = Some(gpu.sprite(4.0, self.h, 1.0, false)?);
            for _ in 0..3 { self.land.push(gpu.sprite(1600.0, 900.0, s, false)?) }
        }
        let c = self.c;
        gpu.paint(self.sky.as_ref().unwrap(), |g| g.fill(rc(0.0, 0.0, 4.0, self.h), 0.0, g.linear(pt(0.0, 0.0), pt(0.0, self.h), &[(0.0, c.d, 1.0), (0.75, mix(c.m, c.d, 0.25), 1.0), (1.0, mix(c.a, c.d, 0.35), 1.0)])));
        gpu.paint(&self.land[0], |g| {
            let r = rc(320.0, 60.0, 1000.0, 1000.0);
            g.fill(r, 500.0, g.radial(pt(820.0, 60.0), 1000.0, 1000.0, pt(820.0, 60.0), &[(0.0, c.m, 1.0), (0.45, c.d, 1.0)]));
            g.line(rc(318.5, 58.5, 1003.0, 1003.0), 501.5, g.linear(pt(0.0, 0.0), pt(1.0, 0.0), &[(0.0, c.a, 1.0)]), 3.0);
        });
        for (i, color) in [c.hill, c.d].into_iter().enumerate() { gpu.paint(&self.land[i + 1], |g| g.shape(&self.shapes.planet_hills[i], 0.0, 0.0, 1.0, color, 1.0, None)) }
        Ok(())
    }

    // ---------- nome da musica ----------

    pub(super) fn make_word(&mut self) {
        self.art += 1;
        let Some(o) = &self.o else { return };
        if o.fx == TitleFx::Off || self.m.title.is_empty() { return }
        self.look = if o.fx == TitleFx::Every { (self.look + 1) % 3 } else { LOOKS.iter().position(|l| l.0 == o.fx).unwrap_or(0) };
        self.making = Some(self.m.title.clone());
    }

    /// O mapa do nome fica pronto em outra tarefa, uma de cada vez: a cena nao para.
    pub(super) fn next_word(&mut self, gpu: &Gpu) {
        if let Ok((art, look, map)) = self.arts.1.try_recv() {
            self.busy = false;
            if art == self.art && let Ok(t) = gpu.picture(&map) { (self.word, self.look, self.age) = (Some(t), look, 0.0) }
        }
        if !self.busy && let Some(title) = self.making.take() {
            let (tx, art, look) = (self.arts.0.clone(), self.art, self.look);
            self.busy = std::thread::Builder::new().spawn(move || {
                let map = title::make(&title, look == 2).unwrap_or(Pic { w: 1, h: 1, px: vec![0; 4] });
                let _ = tx.send((art, look, map));
            }).is_ok();
        }
    }

    /// Faixa de texto do anel: artista e album repetidos ate dar a volta.
    pub(super) fn paint_ring(&mut self, gpu: &Gpu) -> Result<()> {
        let (wide, m) = (4020.0, &self.m);
        let mut one = if m.artist.is_empty() { m.title.clone() } else { m.artist.clone() };
        if !m.album.is_empty() && m.album != m.title { one += &format!("  ★  {}", m.album) }
        if !self.o().ring_text.is_empty() { one = self.o().ring_text.clone() }
        let one = one.to_uppercase() + "  ★  ";
        let s = gpu.sprite(wide, 54.0, (self.n * 1.25).min(1.0), true)?;
        let color = mix(opposite(self.to), WHITE, 0.35);
        gpu.paint(&s, |g| {
            let text = g.words(&one, "Segoe UI", 40.0, 900, None, 1e4, 1.0);
            let w = text.as_ref().map_or(wide, |t| t.width.max(1.0));
            // cada repeticao ocupa uma fatia igual, para a emenda da volta nao aparecer
            let times = (wide / w).round().max(1.0);
            let slot = wide / times;
            for i in 0..times as usize { g.moved(Matrix3x2 { m11: (slot / w).min(1.25) as f32, m12: 0.0, m21: 0.0, m22: 1.0, m31: (i as f64 * slot) as f32, m32: 0.0 }, || g.write(&text, 0.0, 0.0, color, 1.0, true)) }
        });
        self.ring = Some(s);
        Ok(())
    }

    /// Esfera de metal com halo.
    pub(super) fn paint_orb(&mut self, gpu: &Gpu) -> Result<()> {
        if self.orb.is_none() { self.orb = Some(gpu.sprite(108.0, 108.0, self.n.max(0.5), true)?) }
        let c = self.c;
        gpu.paint(self.orb.as_ref().unwrap(), |g| {
            let mid = pt(54.0, 54.0);
            g.fill(rc(0.0, 0.0, 108.0, 108.0), 54.0, g.radial(mid, 54.0, 54.0, mid, &[(0.3, c.a, 0.5), (1.0, c.a, 0.0)]));
            let metal = [(0.0, WHITE, 1.0), (0.16, mix(c.a, WHITE, 0.55), 1.0), (0.45, mix(c.a, BLACK, 0.72), 1.0), (0.74, Rgb(10, 9, 14), 1.0), (0.93, mix(c.warm, BLACK, 0.15), 1.0), (1.0, mix(c.warm, WHITE, 0.5), 1.0)];
            g.fill(rc(27.0, 27.0, 54.0, 54.0), 27.0, g.radial(mid, 54.0 * 0.56, 54.0 * 0.56, pt(27.0 + 54.0 * 0.34, 27.0 + 54.0 * 0.26), &metal));
        });
        Ok(())
    }

    pub(super) fn paint_clock(&mut self, gpu: &Gpu) -> Result<()> {
        let k = self.k * self.o().clock_size as f64 / 100.0;
        let right = matches!(self.o().clock, Corner::LowRight | Corner::TopRight);
        let hour = gpu.g.words(&self.clock_text[0], &self.face, 72.0, 300, Some(76.0), 1e4, 1.0);
        let day = gpu.g.words(&self.clock_text[1], &self.face, 20.0, 400, None, 1e4, 1.0);
        let (a, b) = (hour.as_ref().map_or(0.0, |t| t.width), day.as_ref().map_or(0.0, |t| t.width));
        let (w, h) = (a.max(b), 76.0 + day.as_ref().map_or(27.0, |t| t.height()));
        if self.clock.as_ref().is_none_or(|c| (c.1, c.2) != (w, h)) { self.clock = Some((gpu.sprite(w, h, k, false)?, w, h)) }
        gpu.paint(&self.clock.as_ref().unwrap().0, |g| {
            g.write(&hour, if right { w - a } else { 0.0 }, 0.0, WHITE, 1.0, true);
            g.write(&day, if right { w - b } else { 0.0 }, 76.0, WHITE, SOFT, true);
        });
        Ok(())
    }
}
