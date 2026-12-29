//! O widget de uma barra: estado, animacoes, desenho e mouse. As medidas sao em DIP (1 = um pixel a 100%).
use crate::{app::{App, post_close}, backdrop, bars, design::*, gfx::*, media::{self, Do, Repeat}, settings, t, theme::Rgb};
use std::time::{Duration, Instant};
use windows::Win32::{Foundation::*, Graphics::Direct2D::ID2D1Bitmap, UI::WindowsAndMessaging::*};
use windows_numerics::Matrix3x2;

pub const WIDE: f64 = 220.0; // largura da janela; a pilula se ajusta ao titulo

#[derive(Clone, Copy, PartialEq)]
enum Level { Full, Compact, Disc } // tudo; capa e ondas; so a capa

/// Valor que desliza ate o destino, acelerando e freando.
#[derive(Clone, Copy)]
pub struct Anim { from: f64, to: f64, start: Instant, ms: f64 }
impl Anim {
    pub fn at(v: f64) -> Anim { Anim { from: v, to: v, start: Instant::now(), ms: 0.0 } }
    pub fn go(&mut self, to: f64, ms: u64, delay: u64) {
        if self.to == to { return }
        *self = Anim { from: self.now(), to, start: Instant::now() + Duration::from_millis(delay), ms: ms as f64 };
    }
    pub fn now(&self) -> f64 {
        let p = Instant::now().saturating_duration_since(self.start).as_secs_f64() * 1000.0 / self.ms.max(0.001);
        if p >= 1.0 { return self.to }
        let e = if p < 0.5 { 4.0 * p * p * p } else { 1.0 - (2.0 - 2.0 * p).powi(3) / 2.0 };
        self.from + (self.to - self.from) * e
    }
    pub fn moving(&self) -> bool { self.from != self.to && self.start.elapsed().as_secs_f64() * 1000.0 < self.ms }
}

/// Coisas marcadas para daqui a pouco; o numero descarta as que ficaram velhas.
#[derive(Clone, Copy, PartialEq)]
enum Later { Open(u32), Opened(u32), Wave(u32), Gone(u32), Left(u32), Card(u32), Toast(u32) }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hit { None, Body, Disc, Seek, Prev, Play, Next, Shuffle, Repeat }

pub struct Widget {
    pub index: usize, pub hwnd: HWND,
    surface: Option<Surface>, scale: f64, top: bool,
    x: i32, y: i32, w: i32, h: i32,
    pub shown: bool, visible: bool, expanded: bool, hover: bool, over: bool, controls: bool, dragging: bool,
    scene: u32, leave: u32, toasts: u32,
    later: Vec<(Instant, Later)>,
    small: f64, wide: f64, text_w: f64, level: Level, room: f64,
    offset: Option<i32>, group: Option<i32>, icons_end: i32, last_scan: Option<(i32, i32)>, steady: bool,
    fit: String, track: u32, next_tick: Instant, slide: Instant,
    title: Option<Text>, artist: Option<Text>, toast: Option<Text>, cover: Option<ID2D1Bitmap>,
    root: Anim, pill: Anim, info: Anim, cover_a: Anim, controls_a: Anim, eq: Anim, fill: Anim, line_h: Anim, line_a: Anim, texts: Anim, right: Anim, toast_a: Anim,
    pub hot: Hit, down: Option<(Hit, i32, i32)>,
}

impl Widget {
    pub fn new(index: usize, hwnd: HWND) -> Widget {
        let now = Instant::now();
        let a = Anim::at;
        Widget {
            index, hwnd, surface: None, scale: 1.0, top: false, x: 0, y: 0, w: 0, h: 0,
            shown: false, visible: false, expanded: false, hover: false, over: false, controls: false, dragging: false,
            scene: 0, leave: 0, toasts: 0, later: vec![], small: 30.0, wide: WIDE, text_w: 50.0, level: Level::Full, room: f64::MAX,
            offset: settings::offset(index), group: None, icons_end: i32::MIN, last_scan: None, steady: false, fit: String::new(), track: u32::MAX, next_tick: now, slide: now,
            title: None, artist: None, toast: None, cover: None,
            root: a(0.0), pill: a(30.0), info: a(0.0), cover_a: a(0.0), controls_a: a(0.0), eq: a(1.0), fill: a(0.0), line_h: a(2.0), line_a: a(1.0), texts: a(1.0), right: a(1.0), toast_a: a(0.0),
            hot: Hit::None, down: None,
        }
    }

    fn anims(&self) -> [&Anim; 12] { [&self.root, &self.pill, &self.info, &self.cover_a, &self.controls_a, &self.eq, &self.fill, &self.line_h, &self.line_a, &self.texts, &self.right, &self.toast_a] }
    fn after(&mut self, ms: u64, l: Later) { self.later.push((Instant::now() + Duration::from_millis(ms), l)) }

    // ---------- o que esta tocando ----------

    pub fn on_media(&mut self, app: &mut App) {
        if !app.m.playing && !self.shown { return }
        if self.track != app.m.track { self.show_track(app) }
        if app.m.playing && !self.shown { self.appear(app) }
    }

    fn show_track(&mut self, app: &App) {
        self.track = app.m.track;
        self.cover = None;
        self.fit.clear();
        self.fit_width(app);
        if self.expanded { self.cover_a.go(if app.m.cover.is_some() { 1.0 } else { 0.0 }, 350, 0); self.wave() }
    }

    fn appear(&mut self, app: &mut App) {
        self.scene += 1;
        self.shown = true;
        self.scan(app, true);
        self.fit_width(app);
        self.place(app);
        self.root.go(1.0, 300, 0);
        self.after(900, Later::Open(self.scene));
        self.next_tick = Instant::now() + Duration::from_millis(500);
    }

    /// Mostra as ondas por um momento e depois os botoes.
    fn wave(&mut self) {
        if self.over { return self.show_controls(true) }
        self.scene += 1;
        self.show_controls(false);
        self.after(2200, Later::Wave(self.scene));
    }

    fn show_controls(&mut self, on: bool) {
        self.controls = on;
        let on = on && self.level == Level::Full; // no compacto ficam so as ondas
        self.controls_a.go(if on { 1.0 } else { 0.0 }, 300, 0);
        self.eq.go(if on { 0.0 } else { 1.0 }, 300, 0);
    }

    fn disappear(&mut self, app: &mut App) {
        self.scene += 1;
        (self.shown, self.expanded) = (false, false);
        app.close_card(self.index);
        self.info.go(0.0, 250, 0);
        self.cover_a.go(0.0, 350, 200);
        self.pill.go(self.small, 550, 0);
        self.root.go(0.0, 350, 650);
        self.after(1050, Later::Gone(self.scene));
    }

    /// Um quadro. Devolve em quantos milissegundos quer o proximo.
    pub fn frame(&mut self, app: &mut App) -> u32 {
        let now = Instant::now();
        let mut due = vec![];
        self.later.retain(|l| if l.0 <= now { due.push(l.1); false } else { true });
        for l in due { self.run(app, l) }
        if self.shown && now >= self.next_tick {
            self.next_tick = now + Duration::from_millis(500);
            self.tick(app);
        }
        if self.visible { self.draw(app) }
        let sliding = self.hover && self.level == Level::Full && [&self.title, &self.artist].iter().any(|t| t.as_ref().is_some_and(|t| t.width > self.text_w + 1.0));
        let pace = if self.visible && self.anims().iter().any(|a| a.moving()) { 15 }
            else if self.visible && (sliding || app.m.playing && (app.glass || !self.controls || self.level != Level::Full)) { 33 }
            else if self.shown { 500 } else { u32::MAX };
        self.later.iter().map(|l| l.0.saturating_duration_since(now).as_millis() as u32 + 1).fold(pace, u32::min)
    }

    fn run(&mut self, app: &mut App, l: Later) {
        match l {
            Later::Open(s) if s == self.scene => {
                self.pill.go(self.wide, 650, 0);
                self.info.go(1.0, 350, 300);
                self.after(450, Later::Opened(s));
            }
            Later::Opened(s) if s == self.scene => {
                self.expanded = true;
                self.cover_a.go(if app.m.cover.is_some() { 1.0 } else { 0.0 }, 350, 0);
                self.wave();
            }
            Later::Wave(s) if s == self.scene => self.show_controls(true),
            Later::Gone(s) if s == self.scene => self.place(app),
            Later::Left(n) if n == self.leave => { self.over = false; app.close_card(self.index); self.fit_width(app) }
            Later::Card(n) if n == self.leave && self.expanded && !self.dragging && !app.menu_open() && settings::preview() => app.open_card(self.index),
            Later::Toast(n) if n == self.toasts => {
                self.texts.go(if self.level == Level::Full { 1.0 } else { 0.0 }, 200, 0);
                self.right.go(1.0, 200, 0);
                self.toast_a.go(0.0, 200, 0);
            }
            _ => {}
        }
    }

    /// Duas vezes por segundo, so enquanto o widget aparece: lugar, espaco livre e hora de sumir.
    fn tick(&mut self, app: &mut App) {
        if !app.m.playing {
            let mut wait = settings::hide_after();
            if wait == 0 && app.m.id.is_none() { wait = 30 } // "nunca" vale enquanto o player esta aberto
            if wait > 0 && app.m.last_play.is_none_or(|p| p.elapsed().as_secs() > wait) { return self.disappear(app) }
        }
        // barra sem novidade: uma leitura por segundo; algo mudou: confere logo no passo seguinte
        if std::mem::take(&mut self.steady) {} else if self.allowed() && !app.hidden { self.scan(app, false) }
        self.fit_width(app);
        self.place(app);
    }

    // ---------- lugar na barra ----------

    /// Mede o espaco livre ate os icones. Vale depois de duas leituras iguais, para um aviso passageiro nao contar.
    fn scan(&mut self, app: &App, now: bool) {
        if self.dragging || app.menu_open() { return }
        let Some(bar) = bars::get(self.index).filter(|b| b.usable) else { return };
        let s = bar.scale;
        let right = self.x + self.w;
        let left = right - (self.pill.now().max(self.small) * s) as i32 - 1;
        let (vis, off) = (self.visible, self.offset);
        let anchor = |group: i32| if vis { right } else { group - off.unwrap_or((6.0 * s) as i32) };
        let Some(mut r) = bars::scan(&bar, if vis { (left, right + 1) } else { (0, 0) }, anchor) else { return };
        // o widget pode estar tapando os ultimos icones: se eles continuam ao lado, vale o fim que ja se conhecia
        if vis && self.icons_end > left && r.1 >= left - (40.0 * s) as i32 { r.1 = self.icons_end }
        let same = self.last_scan == Some(r);
        self.last_scan = Some(r);
        self.steady = same;
        if !now && !same { return }
        self.icons_end = r.1;
        if self.index > 0 { self.group = Some(r.0) }
        // 20 px de folga: o proximo icone que abrir aparece ali e o widget encolhe antes de cobri-lo
        self.room = (anchor(r.0) - r.1) as f64 / s - 20.0;
    }

    fn allowed(&self) -> bool {
        match settings::place() {
            settings::Where::Primary => self.index == 0,
            settings::Where::Others => self.index > 0 || bars::others().is_empty(), // sem outra barra, fica na principal
            settings::Where::All => true,
        }
    }
}

/// Os textos cortados deslizam ate o fim e voltam, a 30 px por segundo.
fn slide(t: f64, extra: f64) -> f64 {
    let (go, wait) = ((extra / 30.0).max(0.6), 0.9);
    let t = t % (2.0 * wait + 2.0 * go);
    if t < wait { 0.0 } else if t < wait + go { extra * (t - wait) / go } else if t < 2.0 * wait + go { extra } else { extra * (1.0 - (t - 2.0 * wait - go) / go) }
}

pub fn press(hit: Hit) {
    media::send(match hit { Hit::Prev => Do::Prev, Hit::Play => Do::Toggle, Hit::Next => Do::Next, Hit::Shuffle => Do::Shuffle, Hit::Repeat => Do::Repeat, _ => return });
}

mod card;
pub use card::*;

mod menu;
pub use menu::*;

/// Icones dos botoes: aceso = ligado; apagado = o player nao deixa agora.
impl App {
    pub fn button(&self, g: &Gfx, hit: Hit, hot: bool, x: f64, y: f64, a: f64) {
        if a <= 0.0 { return }
        let (m, i) = (&self.m, &self.icons);
        let (on, can) = match hit { Hit::Shuffle => (m.shuffle, m.can_shuffle), Hit::Repeat => (m.repeat != Repeat::Off, m.can_repeat), Hit::Prev => (false, m.can_prev), Hit::Next => (false, m.can_next), _ => (false, true) };
        let color = if on || hot && can { self.accent } else { self.theme.text };
        let a = a * if !can { 0.3 } else if on || hot { 1.0 } else { 0.75 };
        match hit {
            Hit::Prev => g.shape(&i.prev, x - 4.5, y - 4.5, 1.0, color, a, None),
            Hit::Next => g.shape(&i.next, x - 4.5, y - 4.5, 1.0, color, a, None),
            Hit::Play if m.playing => g.shape(&i.pause, x - 4.5, y - 5.5, 1.0, color, a, None),
            Hit::Play => g.shape(&i.play, x - 4.75, y - 5.5, 1.0, color, a, None),
            _ => {
                let t = if hit == Hit::Shuffle { &i.shuffle } else if m.repeat == Repeat::One { &i.once } else { &i.repeat };
                if let Some(s) = t { g.write(t, x - s.width / 2.0, y - s.height() / 2.0, color, a, true) }
            }
        }
    }

    /// Simbolo do player no lugar da capa, enquanto ela nao chega.
    pub fn logo(&self, g: &Gfx, x: f64, y: f64, size: f64, a: f64) {
        if a <= 0.0 { return }
        let (k, x, y) = (size / 20.0, x - size / 2.0, y - size / 2.0);
        if !self.m.spotify() { return g.shape(&self.icons.note, x, y, k, self.theme.text, a, None) }
        g.rect(rc(x, y, size, size), size, self.theme.text, a);
        for (p, w) in self.icons.logo.iter().zip([2.0, 1.7, 1.4]) { g.shape(p, x, y, k, self.theme.bg, a, Some(w)) }
    }
}

mod pill;
