//! O desenho do fundo 3D: paisagem ou efeito, nome da musica com anel e esferas, painel inclinado, capa em bloco e relogio.
//! Cada parte e pintada uma vez e so de novo quando muda; por quadro, a placa de video apenas move as imagens prontas.
mod scenery;

mod render;

use crate::{cover::{self, Pic}, design::*, gfx::*, gpu::*, media::{self, Snap}, t, theme::Rgb, title, widget::Hit};
use std::{f64::consts::PI, sync::{Arc, mpsc::*}, time::{Duration, Instant}};
use windows::{Win32::{Globalization::*, Graphics::{Direct2D::ID2D1PathGeometry, Direct3D11::ID3D11ShaderResourceView}, System::{Registry::*, SystemInformation::GetLocalTime}}, core::*};
use windows_numerics::Matrix3x2;
mod colors;
mod geometry;
mod panel;
use colors::*;
use geometry::*;
use panel::Panel;

const LOOKS: [(TitleFx, Fx); 3] = [(TitleFx::Neon, Fx::Neon), (TitleFx::Flame, Fx::Flame), (TitleFx::Chrome, Fx::Chrome)];
const ORBS: [[f64; 6]; 4] = [[150.0, 84.0, 40.0, 0.8, 13.0, 26.0], [1492.0, 424.0, 54.0, 0.62, 17.0, 38.0], [1424.0, 66.0, 20.0, 1.05, 10.0, 18.0], [74.0, 410.0, 24.0, 0.9, 11.0, 20.0]];

struct Shapes { planet_hills: [ID2D1PathGeometry; 2], icons: [ID2D1PathGeometry; 7] }

/// O que mudou e precisa ser pintado de novo.
#[derive(Default)]
struct Dirty { colors: bool, text: bool, seek: bool, bar: bool, clock: bool, any: bool }

/// O que cobre o fundo: nada, uma previa desenhada na cena ou o video do Spotify atras dela.
pub enum Cover<'a> { None, Clip(&'a Tex, f64), Behind }

pub struct Scene {
    w: f64, h: f64, k: f64, p: f64, n: f64, pub middle: bool,
    o: Option<Design>, m: Arc<Snap>, shapes: Shapes, face: String,
    c: Colors, from: Rgb, to: Rgb, fade: f64, dirty: Dirty,
    panel: Option<Panel>, land: Vec<Sprite>, sky: Option<Sprite>, low: Target, orb: Option<Sprite>, ring: Option<Sprite>, clock: Option<(Sprite, f64, f64)>,
    image: Option<(Tex, f64, f64, f64, f64)>, solid: Rgb, mode: Mode,
    word: Option<Tex>, look: usize, art: u32, arts: (Sender<(u32, usize, Pic)>, Receiver<(u32, usize, Pic)>), making: Option<String>, busy: bool,
    faces: [Option<Tex>; 2], track: String, shown: u32, seen: bool,
    time: [String; 2], clock_text: [String; 2], done: f64, toast: Option<(String, Instant)>, state: String,
    hero_at: (f64, f64), pub centre: (f64, f64), hot: Hit,
    x: f64, y: f64, t: f64, live: f64, spin: f64, spin_to: f64, amp: f64, veil: f64, pulse: f64, age: f64, turn: f64, force: f64, last: Vec<f32>,
    orbit: f64, tilt: (f64, f64), float: f64, lift: (f64, f64),
}

#[derive(Clone, Copy, PartialEq)]
enum Mode { Land, Smoke, Liquid, Picture, Solid }

impl Scene {
    pub fn new(gpu: &Gpu) -> Result<Scene> {
        let (w, h) = (gpu.w as f64, gpu.h as f64);
        let k = (w / 1920.0).min(h / 1080.0);
        let p = |s| gpu.g.path(s);
        let shapes = Shapes {
            planet_hills: [p("M0,900 V560 L110,470 L230,610 L340,560 L480,690 L620,610 L760,700 L900,720 L1080,620 L1200,690 L1350,540 L1470,610 L1600,500 V900 Z")?, p("M0,900 V690 L160,640 L330,760 L520,800 L800,830 L1100,790 L1290,730 L1430,660 L1600,720 V900 Z")?],
            icons: [p("M3,7 H7 L16,17 H21 M3,17 H7 L16,7 H21 M18,4 L21,7 L18,10 M18,14 L21,17 L18,20")?, p("M19,5 V19 L8,12 Z M5,5 V19")?, p("M7,5 H10 V19 H7 Z M14,5 H17 V19 H14 Z")?, p("M8,5 V19 L19,12 Z")?, p("M5,5 V19 L16,12 Z M19,5 V19")?, p("M4,12 V9 Q4,6 7,6 H20 M17,3 L20,6 L17,9 M20,12 V15 Q20,18 17,18 H4 M7,15 L4,18 L7,21")?, p("M11,10.5 L12.5,9.5 V14.5")?],
        };
        // fumaca nao tem detalhe fino: desenhada menor e esticada, custa bem menos
        let cut = 0.6 / k.max(1.0);
        let low = gpu.target((w * cut) as u32, (h * cut) as u32, false)?;
        Ok(Scene {
            w, h, k, p: k, n: k, middle: true, o: None, m: Default::default(), shapes, face: gpu.g.font(&["Segoe UI Variable Display".into(), "Segoe UI".into()]),
            c: Colors::of(PURPLE), from: PURPLE, to: PURPLE, fade: 1.0, dirty: Dirty::default(),
            panel: None, land: vec![], sky: None, low, orb: None, ring: None, clock: None, image: None, solid: BLACK, mode: Mode::Smoke,
            word: None, look: 0, art: 0, arts: channel(), making: None, busy: false, faces: [None, None], track: "?".into(), shown: u32::MAX, seen: false,
            time: Default::default(), clock_text: Default::default(), done: 0.0, toast: None, state: String::new(), hero_at: (0.0, 0.0), centre: (w / 2.0, h / 2.0), hot: Hit::None,
            x: 0.0, y: 0.0, t: 0.0, live: 0.0, spin: 0.0, spin_to: 0.0, amp: 0.0, veil: 0.0, pulse: 0.0, age: 9.0, turn: 34.0, force: 1.0, last: vec![], orbit: 0.0, tilt: (0.0, 0.0), float: 0.0, lift: (0.0, 0.0),
        })
    }

    fn o(&self) -> &Design { self.o.as_ref().expect("design") }
    pub fn has_fx(&self) -> bool { self.o.as_ref().is_some_and(|o| o.fx != TitleFx::Off) }
    fn music(&self) -> bool { self.m.id.is_some() && !self.m.title.is_empty() }
    pub fn has_panel(&self) -> bool { self.music() && self.o().panel }
    /// Onde o painel recebe o mouse, em pixels: esquerda, topo, direita, embaixo.
    pub fn area(&self) -> (f64, f64, f64, f64) {
        let (x, y) = ((PW / 2.0 + 26.0) * self.p, (PH / 2.0 + 26.0) * self.p);
        (self.centre.0 - x, self.centre.1 - y, self.centre.0 + x, self.centre.1 + y)
    }

    // ---------- escolhas do usuario ----------

    /// Poe na tela as escolhas do usuario. So refaz o que mudou.
    pub fn apply(&mut self, gpu: &Gpu, d: Design) {
        let old = self.o.replace(d.clone());
        let new = |f: fn(&Design) -> i32| old.as_ref().is_none_or(|o| f(o) != f(&d));
        // 100% = painel com um terco da largura da tela e nome com dois tercos
        (self.p, self.n) = (self.k * 0.7 * d.panel_size as f64 / 100.0, self.k * 0.85 * d.name_size as f64 / 100.0);
        if new(|d| d.panel_size) || new(|d| d.panel as i32) { self.panel = None }
        if new(|d| d.name_size) { (self.orb, self.ring) = (None, None) }
        if new(|d| d.orbs as i32) || new(|d| d.ring as i32) { (self.orb, self.ring) = (None, None) }
        if new(|d| d.panel_solid) { self.dirty.colors = true }
        if new(|d| d.clock_size) || new(|d| d.clock as i32) { self.clock = None }
        if old.as_ref().is_some_and(|o| o.color != d.color) { self.recolor(false) }
        if new(|d| d.fx as i32) { self.make_word() }
        if old.as_ref().is_none_or(|o| o.ring_text != d.ring_text) { self.ring = None }
        if old.as_ref().is_none_or(|o| (o.scenery, &o.file, o.fit, o.blur, o.fx) != (d.scenery, &d.file, d.fit, d.blur, d.fx)) { self.scenery(gpu) }
        self.arrange();
        self.dirty.any = true;
    }

    /// Nome e painel num eixo so, com o conjunto centrado na altura livre. Margem das bordas: 64; entre os dois: 56.
    /// Com icones na tela, o eixo vai para a direita.
    fn arrange(&mut self) {
        let (k, n, p, fx) = (self.k, self.n, self.p, self.has_fx());
        let o = self.o();
        let (edge, free) = (64.0 * k, self.h - BAR * k);
        let top = 70.0 * n;
        let name = if fx { (if o.ring { 484.0 } else { 360.0 } - 70.0) * n } else { 0.0 };
        let panel = if o.panel { PH * p } else { 0.0 };
        let gap = if name > 0.0 && panel > 0.0 { 56.0 * k } else { 0.0 };
        let y = ((free - name - gap - panel) / 2.0).max(edge / 2.0);
        let axis = if self.middle { self.w / 2.0 } else { self.w - edge - (if fx { 715.0 * n } else { 0.0 }).max(PW / 2.0 * p) };
        let at = (axis - HERO.0 / 2.0 * n + self.w * o.name_x as f64 / 100.0, y - top + self.h * o.name_y as f64 / 100.0);
        let to = o.place.map_or((axis, y + name + gap + PH * p / 2.0), |(x, y)| (x as f64, y as f64));
        self.hero_at = at;
        self.move_to(to);
    }

    pub fn move_to(&mut self, c: (f64, f64)) {
        let (x, y) = ((PW / 2.0 + 10.0) * self.p, (PH / 2.0 + 10.0) * self.p);
        self.centre = (c.0.clamp(x, x.max(self.w - x)), c.1.clamp(y, y.max(self.h - y - BAR * self.k)));
        self.dirty.any = true;
    }

    fn recolor(&mut self, still: bool) {
        let to = cover::readable(self.o().color.or(self.m.color.map(vivid)).unwrap_or(PURPLE), BLACK);
        (self.from, self.to, self.fade) = (self.c.a, to, if still { 1.0 } else { 0.0 });
        if still { self.c = Colors::of(to); self.dirty.colors = true }
        self.ring = None;
    }

    // ---------- estado ----------

    /// Le o player atual. Com animacao, a capa gira para a musica nova.
    pub fn show_media(&mut self, gpu: &Gpu, m: Arc<Snap>, still: bool) {
        let first = !std::mem::replace(&mut self.seen, true);
        let key = |m: &Snap| (m.playing, m.shuffle, m.repeat, m.can_shuffle, m.can_repeat, m.can_prev, m.can_next);
        if first || key(&m) != key(&self.m) { self.dirty.bar = true }
        self.m = m;
        self.dirty.any = true;
        self.show_state();
        self.show_time();
        let id = format!("{}\n{}", self.m.title, self.m.artist);
        let song = id != self.track;
        if !song && self.shown == self.m.track { return }
        (self.track, self.shown) = (id, self.m.track);
        self.dirty.text = true;
        if song { self.spin_to += 180.0; if still { self.spin = self.spin_to } }
        let f = (self.spin_to / 180.0).round() as usize % 2;
        self.faces[f] = self.m.cover.as_ref().and_then(|c| gpu.picture(c).ok());
        self.recolor(still);
        if song { self.make_word() }
        if self.o().scenery == Scenery::Cover { self.scenery(gpu) }
    }

    fn show_state(&mut self) {
        if self.toast.as_ref().is_some_and(|t| t.1 <= Instant::now()) { self.toast = None }
        let s = self.toast.as_ref().map_or_else(|| if self.m.playing { t("Now playing", "Tocando agora") } else { t("Paused", "Em pausa") }.into(), |t| t.0.clone());
        if s != self.state { self.state = s; self.dirty.text = true }
    }

    pub fn toast(&mut self, text: String) { self.toast = Some((text, Instant::now() + Duration::from_millis(1500))); self.show_state() }

    pub fn show_time(&mut self) {
        let part = self.m.part();
        let time = [media::clock((self.m.end as f64 * part) as i64), media::clock(self.m.end)];
        let done = (440.0 * part * 2.0).round() / 2.0;
        if time != self.time || done != self.done { (self.time, self.done, self.dirty.seek) = (time, done, true) }
        self.show_state();
    }

    pub fn show_clock(&mut self) {
        let (mut hour, mut day, mut month) = ([0; 40], [0; 60], [0; 60]);
        let text = unsafe {
            let now = GetLocalTime();
            GetTimeFormatEx(PCWSTR::null(), TIME_NOSECONDS, Some(&now), None, Some(&mut hour));
            GetDateFormatEx(PCWSTR::null(), ENUM_DATE_FORMATS_FLAGS(0), Some(&now), w!("dddd"), Some(&mut day), None);
            let mut form = [0; 80]; // "24 de dezembro", "December 24": cada idioma tem o seu
            GetLocaleInfoEx(PCWSTR::null(), LOCALE_SMONTHDAY, Some(&mut form));
            GetDateFormatEx(PCWSTR::null(), ENUM_DATE_FORMATS_FLAGS(0), Some(&now), PCWSTR(form.as_ptr()), Some(&mut month), None);
            let s = |b: &[u16]| String::from_utf16_lossy(&b[..b.iter().position(|c| *c == 0).unwrap_or(0)]);
            [s(&hour), format!("{}, {}", s(&day), s(&month))]
        };
        if text != self.clock_text { (self.clock_text, self.dirty.clock) = (text, true) }
    }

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

}

fn reg(key: PCWSTR, value: PCWSTR) -> Option<String> {
    let mut b = [0u16; 520];
    let mut n = size_of_val(&b) as u32;
    unsafe { RegGetValueW(HKEY_CURRENT_USER, key, value, RRF_RT_REG_SZ, None, Some(b.as_mut_ptr() as _), Some(&mut n)).ok().ok()? };
    Some(String::from_utf16_lossy(&b[..b.iter().position(|c| *c == 0).unwrap_or(0)]))
}
