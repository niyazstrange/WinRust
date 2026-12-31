use super::*;

impl Scene {
    /// Pinta de novo o que mudou.
    pub(super) fn prepare(&mut self, gpu: &Gpu) -> Result<()> {
        self.next_word(gpu);
        let d = std::mem::take(&mut self.dirty);
        if self.o().clock == Corner::Hidden { self.clock = None } else if d.clock || self.clock.is_none() { self.paint_clock(gpu)? }
        if self.mode == Mode::Land && (d.colors || self.sky.is_none()) { self.paint_land(gpu)? }
        if self.music() && self.has_fx() {
            if self.o().orbs && (d.colors || self.orb.is_none()) { self.paint_orb(gpu)? }
            if self.o().ring && self.ring.is_none() { self.paint_ring(gpu)? }
        }
        if !self.has_panel() { self.panel = None; return Ok(()) }
        let new = self.panel.is_none();
        if new { self.panel = Some(self.make_panel(gpu)?) }
        let p = self.panel.as_ref().unwrap();
        if new || d.colors { self.paint_glass(gpu, p) }
        if new || d.colors || d.bar { self.paint_bar(gpu, p) }
        if new || d.text || d.bar { self.paint_text(gpu, p) }
        if new || d.seek { self.paint_seek(gpu, p) }
        Ok(())
    }

    /// false quando nada mudou desde o ultimo quadro: nada a mostrar.
    pub fn draw(&mut self, gpu: &Gpu, cover: Cover, clip_new: bool) -> Result<bool> {
        let covers = match &cover { Cover::None => 0.0, Cover::Clip(_, a) => 1.0 + a, Cover::Behind => 3.0 };
        let still = self.dirty.any || self.dirty.colors || self.dirty.text || self.dirty.seek || self.dirty.bar || self.dirty.clock;
        let now: Vec<f32> = [self.x, self.y, if self.live > 0.0 { self.t } else { 0.0 }, self.live, self.spin, self.fade, self.veil, self.pulse, self.amp, self.age.min(0.95), covers].map(|v| v as f32).to_vec();
        self.prepare(gpu)?;
        if !still && !clip_new && now == self.last && self.age >= 0.95 { return Ok(false) }
        self.last = now;

        let (o, c) = (self.o(), self.c);
        let f = self.force.min(1.6);
        let all = Const { cold: f4(c.a), hot: f4(c.warm), mid: f4(c.m), t: [self.t as f32, self.pulse as f32, (self.x * f) as f32, (self.y * f) as f32], k: [1.0, 0.0, 0.0, 0.0] };
        let k = |a: f64| Const { k: [a as f32, 0.0, 0.0, 0.0], ..all };
        let img = |t: &Tex, v: &[V], a: f64| if a > 0.0 { gpu.draw(Fx::Image, Some(&t.srv), v, &k(a), true) };
        // efeito desenhado menor e depois esticado
        let small = |fx: Fx, map: Option<&ID3D11ShaderResourceView>, part: f64| {
            let (w, h) = (self.low.tex.w, self.low.tex.h);
            let (pw, ph) = (((w as f64 * part) as u32).max(1), ((h as f64 * part) as u32).max(1));
            gpu.begin(Some(&self.low), Some([0.0; 4]), Some((pw, ph)));
            gpu.draw(fx, map, &full([1.0, 1.0]), &all, false);
            [(pw as f32 - 0.5) / w as f32, (ph as f32 - 0.5) / h as f32]
        };
        let smoke = o.clip_smoke as f64 / 100.0 * self.veil;
        // as duas usam o mesmo alvo pequeno: a do fundo entra na tela antes de a outra ser desenhada
        let hidden = matches!(cover, Cover::Behind) || matches!(cover, Cover::Clip(_, a) if a >= 1.0);
        let under = match self.mode { _ if hidden => None, Mode::Smoke => Some(small(Fx::Smoke, None, 1.0)), Mode::Liquid => Some(small(Fx::Liquid, self.image.as_ref().map(|i| &i.0.srv), 2.0 / 3.0)), _ => None };
        gpu.begin(None, Some(if matches!(cover, Cover::Behind) { [0.0; 4] } else { [0.0, 0.0, 0.0, 1.0] }), None);
        let (dx, dy) = (-self.x * f, -self.y * 0.45 * f);
        if !hidden {
            if let Some(uv) = under { img(&self.low.tex, &full(uv), 1.0) }
            match self.mode {
                Mode::Land => if let Some(sky) = &self.sky {
                    img(&sky.tex, &full([1.0, 1.0]), 1.0);
                    let s = (self.w / 1600.0).max(self.h / 900.0) * 1.1;
                    for (l, depth) in self.land.iter().zip([12.0, 24.0, 46.0]) { img(&l.tex, &self.rect((self.w - 1600.0 * s) / 2.0 + dx * depth, (self.h - 900.0 * s) / 2.0 + dy * depth, 1600.0 * s, 900.0 * s, [1.0, 1.0]), 1.0) }
                },
                Mode::Picture => if let Some((t, x, y, w, h)) = &self.image { img(t, &self.rect(x + dx * 14.0, y + dy * 14.0, *w, *h, [1.0, 1.0]), 1.0) },
                Mode::Solid => gpu.draw(Fx::Flat, None, &full([1.0, 1.0]), &Const { cold: f4(self.solid), ..k(1.0) }, true),
                _ => {}
            }
            if o.dim > 0 { gpu.draw(Fx::Flat, None, &full([1.0, 1.0]), &Const { cold: [0.0; 4], ..k(o.dim as f64 / 100.0) }, true) }
        }
        if let Cover::Clip(t, a) = &cover {
            let (w, h) = (t.w as f64, t.h as f64);
            let s = (self.w / w).max(self.h / h);
            img(t, &self.rect((self.w - w * s) / 2.0, (self.h - h * s) / 2.0, w * s, h * s, [1.0, 1.0]), *a);
        }
        // efeito do clipe: mais escuro, com a cor da capa e as bordas fechadas, para o nome e o painel lerem bem
        if self.veil > 0.0 {
            let v = self.veil;
            gpu.draw(Fx::Veil, None, &full([1.0, 1.0]), &Const { k: [1.0, (v * o.clip_dim as f64 / 100.0) as f32, (v * o.clip_tint as f64 / 100.0 * (0.8 + 0.5 * self.pulse)) as f32, (v * (o.clip_dim as f64 / 50.0).min(1.0)) as f32], ..all }, true);
            if smoke > 0.0 {
                let uv = small(Fx::Fog, None, 2.0 / 3.0);
                gpu.begin(None, None, None);
                img(&self.low.tex, &full(uv), smoke);
            }
        }
        if self.music() && self.has_fx() { self.draw_hero(gpu, &all) }
        if let Some(p) = &self.panel { self.draw_panel(gpu, p, &all) }
        if let Some((s, w, h)) = &self.clock {
            let z = self.k * o.clock_size as f64 / 100.0;
            let (w, h, edge) = (w * z, h * z, 64.0 * self.k);
            let (right, low) = (matches!(o.clock, Corner::LowRight | Corner::TopRight), matches!(o.clock, Corner::LowRight | Corner::LowLeft));
            let (x, y) = (if right { self.w - edge - w } else { edge }, if low { self.h - BAR * self.k - edge - h } else { edge });
            img(&s.tex, &self.rect(x.round(), y.round(), s.tex.w as f64, s.tex.h as f64, [1.0, 1.0]), 1.0);
        }
        Ok(true)
    }

    /// Nome da musica com o efeito, um anel 3D girando por tras e pela frente dele e esferas soltas em volta.
    pub(super) fn draw_hero(&self, gpu: &Gpu, all: &Const) {
        let (o, t, n, force, sway) = (self.o(), self.t, self.n, self.force, self.force * self.live);
        let come = 1.0 - (1.0 - (self.age / 0.9).min(1.0)).powi(3);
        let glow = 0.35 + 0.65 * come;
        let at = (self.hero_at.0 + self.x * 12.0 * force, self.hero_at.1 + ((t * 0.5).sin() * 6.0 * sway + (1.0 - come) * 26.0 + self.y * 6.0 * force) * self.k);
        let mid = (at.0 + HERO.0 / 2.0 * n, at.1 + HERO.1 / 2.0 * n);
        let mut ring = vec![];
        if let (true, Some(_)) = (o.ring, &self.ring) {
            let (ax, ay) = (10.5 + self.y * 3.0 * force.min(1.0) + (t * 0.4).sin() * 1.2 * sway, self.x * 6.0 * force);
            let v = |i: usize, s: f64| {
                let a = 2.0 * PI * i as f64 / 96.0;
                let p = rot_y(rot_x(rot_y([640.0 * a.sin(), s * 27.0, 640.0 * a.cos()], -self.orbit), ax), ay);
                V { p: project(p, mid, n, (self.w, self.h)), uv: [i as f32 / 96.0, if s > 0.0 { 0.0 } else { 1.0 }], e: p[2] as f32 }
            };
            for i in 0..96 { let q = [v(i, 1.0), v(i, -1.0), v(i + 1, 1.0), v(i + 1, -1.0)]; ring.extend([0, 1, 3, 0, 3, 2].map(|j| q[j])) }
        }
        let half = |side: f32, light: f64| if let Some(r) = &self.ring { gpu.draw(Fx::Image, Some(&r.tex.srv), &ring, &Const { k: [(light * glow) as f32, side, 0.0, 0.0], ..*all }, true) };
        half(-1.0, 0.5);
        if let Some(w) = &self.word {
            let (kx, ky) = (((t * 0.3).sin() * 0.8 * sway).to_radians().tan(), (self.x * 1.6 * force).to_radians().tan());
            let (hw, hh) = (HERO.0 / 2.0 * n, HERO.1 / 2.0 * n);
            let p = |x: f64, y: f64| { let (x, y) = (mid.0 + x + y * kx, mid.1 + y + x * ky); [(x / self.w * 2.0 - 1.0) as f32, (1.0 - y / self.h * 2.0) as f32, 0.0, 1.0] };
            gpu.draw(LOOKS[self.look].1, Some(&w.srv), &quad([p(-hw, -hh), p(hw, -hh), p(hw, hh), p(-hw, hh)], [1.0, 1.0]), &Const { k: [(come * glow) as f32, 0.0, 0.0, 0.0], ..*all }, true);
        }
        half(1.0, 1.0);
        if let (true, Some(s)) = (o.orbs, &self.orb) {
            for [x, y, size, speed, reach, depth] in ORBS {
                let (mx, my) = (self.x * depth * force, (t * speed + depth).sin() * reach + self.y * depth * force);
                gpu.draw(Fx::Image, Some(&s.tex.srv), &self.rect(at.0 + (x - size + mx) * n, at.1 + (y - size + my) * n, size * 2.0 * n, size * 2.0 * n, [1.0, 1.0]), &Const { k: [glow as f32, 0.0, 0.0, 0.0], ..*all }, true);
            }
        }
    }
}
