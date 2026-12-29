use super::*;

impl Scene {
    /// Um quadro. mx e my vao de -1 a 1; force 0 = parado. Sem musica, tudo assenta e o desenho para de gastar.
    pub fn step(&mut self, dt: f64, mx: f64, my: f64, force: f64, beat: f64, covered: bool) {
        let near = |v: f64, to: f64, by: f64| if (to - v).abs() < 0.0008 { to } else { v + (to - v) * by };
        let on = |v: f64| if force > 0.0 { v } else { 0.0 };
        let soft = |s: f64| 1.0 - (-dt * s).exp();
        let play = if self.m.playing && force > 0.0 { 1.0 } else { 0.0 };
        self.force = force;
        self.live = near(self.live, play, soft(3.2));
        if self.live > 0.0 { self.t += dt }
        (self.x, self.y) = (near(self.x, on(mx), soft(3.2)), near(self.y, on(my), soft(3.2)));
        self.spin = if force > 0.0 { near(self.spin, self.spin_to, soft(4.5)) } else { self.spin_to };
        if self.spin == self.spin_to && self.spin >= 360.0 { self.spin -= 360.0; self.spin_to -= 360.0 }
        let (sway, t) = (force * self.live, self.t);
        self.tilt = (self.y * 2.6 * force + (t * 0.27).cos() * 0.8 * sway, self.x * 3.6 * force + (t * 0.32).sin() * 1.3 * sway);
        self.float = (t * 0.55).sin() * 5.0 * sway;
        self.turn = 34.0 + self.spin + (t * 0.45).sin() * 4.0 * sway;
        self.lift = ((t * 0.7 + 1.0).sin() * 4.0 * sway, (self.spin * PI / 180.0).sin().abs() * 95.0); // sobe ao girar, para nao entrar no painel
        if self.fade < 1.0 {
            self.fade = (self.fade + dt * 1.6).min(1.0);
            self.c = Colors::of(mix(self.from, self.to, self.fade));
            self.dirty.colors = true;
        }
        self.pulse = if self.has_fx() && force > 0.0 { beat * (0.6 + force * 0.3).min(1.0) * self.o().beat as f64 / 100.0 } else { 0.0 };
        self.age = (self.age + dt).min(9.0);
        if self.live > 0.0 { self.orbit = (self.orbit + dt * 9.0 * self.o().ring_speed as f64 / 100.0) % 360.0 }
        self.veil = near(self.veil, if covered { 1.0 } else { 0.0 }, if force > 0.0 { soft(3.0) } else { 1.0 });
        self.amp = near(self.amp, play, soft(4.0));
    }

    /// Pinta de novo o que mudou.
    fn prepare(&mut self, gpu: &Gpu) -> Result<()> {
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

    // ---------- desenho ----------

    pub(super) fn rect(&self, x: f64, y: f64, w: f64, h: f64, uv: [f32; 2]) -> [V; 6] {
        let p = |x: f64, y: f64| [(x / self.w * 2.0 - 1.0) as f32, (1.0 - y / self.h * 2.0) as f32, 0.0, 1.0];
        quad([p(x, y), p(x + w, y), p(x + w, y + h), p(x, y + h)], uv)
    }

    /// Ponto do espaco do painel (origem no centro dele) depois da inclinacao.
    fn lean(&self, p: P3) -> P3 { let p = rot_y(rot_x(p, self.tilt.0), self.tilt.1); [p[0], p[1] + self.float, p[2]] }

    /// Ponto do painel, contado do canto de cima, na tela.
    fn spot(&self, x: f64, y: f64, z: f64) -> (f64, f64) {
        let p = self.lean([x - PW / 2.0, PH / 2.0 - y, z]);
        let k = self.p / (1.0 - p[2] / NEAR);
        (self.centre.0 + p[0] * k, self.centre.1 - p[1] * k)
    }

    fn piece(&self, x: f64, y: f64, w: f64, h: f64, z: f64) -> [V; 6] {
        let p = |x: f64, y: f64| project(self.lean([x - PW / 2.0, PH / 2.0 - y, z]), self.centre, self.p, (self.w, self.h));
        quad([p(x, y), p(x + w, y), p(x + w, y + h), p(x, y + h)], [1.0, 1.0])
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
    fn draw_hero(&self, gpu: &Gpu, all: &Const) {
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

    fn draw_panel(&self, gpu: &Gpu, p: &Panel, all: &Const) {
        // o bloco da capa primeiro, a parte, para as bordas sairem lisas
        let m = |q: P3| { let q = rot_y(rot_x(q, 3.0), self.turn); self.lean([q[0] * 0.86 - 244.0, q[1] * 0.86 + self.lift.0, q[2] * 0.86 + 60.0 + self.lift.1]) };
        let side = p.cube.tex.w as f64;
        let c = m([0.0; 3]);
        let z = self.p / (1.0 - c[2] / NEAR);
        let corner = ((self.centre.0 + c[0] * z - side / 2.0).round(), (self.centre.1 - c[1] * z - side / 2.0).round());
        let v = |q: P3, uv: [f64; 2]| V { p: project(m(q), (self.centre.0 - corner.0, self.centre.1 - corner.1), self.p, (side, side)), uv: uv.map(|v| v as f32), e: 0.0 };
        let rim: Vec<(f64, f64)> = [(1.0, 1.0, 0), (-1.0, 1.0, 90), (-1.0, -1.0, 180), (1.0, -1.0, 270)].into_iter().flat_map(|(x, y, from)| (0..=10).map(move |i| { let a = ((from + i * 9) as f64).to_radians(); (x * 124.0 + 28.0 * a.cos(), y * 124.0 + 28.0 * a.sin()) })).collect();
        let n = rim.len();
        // so o que esta de frente para a camera; num bloco convexo isso basta
        let front = |t: &[V; 3]| { let q = t.map(|v| (v.p[0] / v.p[3], v.p[1] / v.p[3])); (q[1].0 - q[0].0) * (q[2].1 - q[0].1) - (q[2].0 - q[0].0) * (q[1].1 - q[0].1) > 0.0 };
        gpu.begin(Some(&p.cube), Some([0.0; 4]), None);
        let mut tri = vec![];
        for i in 0..n {
            let (a, b) = (rim[i], rim[(i + 1) % n]);
            let q = [[a.0, a.1, 27.0], [a.0, a.1, -27.0], [b.0, b.1, -27.0], [b.0, b.1, 27.0]].map(|q| v(q, [0.0, 0.0]));
            for t in [[q[0], q[1], q[2]], [q[0], q[2], q[3]]] { if front(&t) { tri.extend(t) } }
        }
        gpu.draw(Fx::Flat, None, &tri, &Const { cold: f4(self.c.edge), ..*all }, true);
        for (f, dir) in [(0, 1.0), (1, -1.0)] {
            tri.clear();
            let q = |p: (f64, f64)| v([p.0 * dir, p.1, 27.0 * dir], [0.5 + p.0 / 304.0, 0.5 - p.1 / 304.0]);
            for i in 0..n { let t = [q((0.0, 0.0)), q(rim[i]), q(rim[(i + 1) % n])]; if front(&t) { tri.extend(t) } }
            let img = self.faces[f].as_ref();
            let cut = img.map_or([1.0, 1.0], |t| { let s = t.w.min(t.h) as f32; [s / t.w as f32, s / t.h as f32] });
            gpu.draw(Fx::Face, img.map(|t| &t.srv), &tri, &Const { mid: f4(self.c.d), k: [1.0, if img.is_some() { 1.0 } else { 0.0 }, cut[0], cut[1]], ..*all }, true);
        }
        gpu.end(&p.cube);
        gpu.begin(None, None, None);

        // de tras para a frente
        let put = |s: &Sprite, x: f64, y: f64, w: f64, h: f64, z: f64| gpu.draw(Fx::Image, Some(&s.tex.srv), &self.piece(x - PAD, y - PAD, w + 2.0 * PAD, h + 2.0 * PAD, z), all, true);
        gpu.draw(Fx::Image, Some(&p.shadow.tex.srv), &self.piece(-40.0, 40.0, PW + 80.0, PH + 60.0, -70.0), all, true);
        put(&p.back, 0.0, 0.0, PW, PH, -34.0);
        put(&p.glass, 0.0, 0.0, PW, PH, 0.0);
        // margem de 56 dos lados e 44 em cima e embaixo; capa e controles com o mesmo respiro
        put(&p.text, X, 44.0, 440.0, 134.0, 52.0);
        gpu.draw(Fx::Wave, None, &self.piece(X - PAD, 180.0 - PAD, 440.0 + 2.0 * PAD, 60.0 + 2.0 * PAD, 44.0), &Const { k: [1.0, self.amp as f32, 0.0, 0.0], ..*all }, true);
        put(&p.seek, X, 246.0, 440.0, 62.0, 40.0);
        put(&p.bar, X, 316.0, 440.0, 88.0, 50.0);
        gpu.draw(Fx::Image, Some(&p.cube.tex.srv), &self.rect(corner.0, corner.1, side, side, [1.0, 1.0]), all, true);
    }

    // ---------- mouse ----------

    fn button(&self, x: f64, y: f64) -> Hit {
        for (hit, bx, size) in BUTTONS {
            let (y0, y1) = (316.0 + 44.0 - size / 2.0, 316.0 + 44.0 + size / 2.0);
            let (a, b) = (self.spot(X + bx, y0, 50.0), self.spot(X + bx + size, y1, 50.0));
            if x >= a.0 && x <= b.0 && y >= a.1 && y <= b.1 && state(&self.m, hit).1 { return hit }
        }
        Hit::None
    }

    /// true quando ha algo para clicar embaixo do ponteiro.
    pub fn hover(&mut self, p: Option<(f64, f64)>) -> bool {
        let hit = p.map_or(Hit::None, |(x, y)| if self.has_panel() { self.button(x, y) } else { Hit::None });
        if hit != self.hot { (self.hot, self.dirty.bar) = (hit, true) }
        hit != Hit::None || p.is_some_and(|p| self.target(p).is_some())
    }

    /// O que esta embaixo do ponteiro: um botao, a linha do tempo ou nada (arrastar o painel).
    pub fn target(&self, (x, y): (f64, f64)) -> Option<Do> {
        match self.button(x, y) { Hit::Shuffle => return Some(Do::Shuffle), Hit::Prev => return Some(Do::Prev), Hit::Play => return Some(Do::Toggle), Hit::Next => return Some(Do::Next), Hit::Repeat => return Some(Do::Repeat), _ => {} }
        let (a, b) = (self.spot(X, 247.0, 40.0), self.spot(X + 440.0, 307.0, 40.0));
        (self.has_panel() && x >= a.0 && x <= b.0 && y >= a.1 && y <= b.1).then_some(Do::Seek((x - a.0) / (b.0 - a.0)))
    }

    /// Onde cada controle aparece na tela, para o teste clicar no lugar certo.
    pub fn spots(&self) -> String {
        let mut s: Vec<String> = BUTTONS.iter().map(|(h, x, z)| { let p = self.spot(X + x + z / 2.0, 360.0, 50.0); format!("{h:?}={:.0},{:.0}", p.0, p.1) }).collect();
        let p = self.spot(X + 330.0, 267.0, 40.0);
        s.push(format!("Seek={:.0},{:.0}", p.0, p.1));
        s.join(";")
    }
}
