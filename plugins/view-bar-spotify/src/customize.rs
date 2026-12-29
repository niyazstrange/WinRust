//! Janela Personalizar: cada mudanca vai para o settings.ini e o fundo 3D aplica na hora.
//! Desenhada aqui mesmo, no jeito do Windows 11, claro ou escuro; so existe na memoria enquanto esta aberta.
use crate::{app, design::*, gfx::*, settings, t, theme::Rgb, widget::{SCENERIES, TITLES}};
use std::cell::RefCell;
use windows::{Win32::{Foundation::*, Graphics::{Direct2D::ID2D1PathGeometry, Dwm::*, Gdi::*}, System::{Com::*, DataExchange::*, LibraryLoader::GetModuleHandleW, Memory::*, Ole::CF_UNICODETEXT, Registry::*}, UI::{HiDpi::GetDpiForWindow, Input::KeyboardAndMouse::*, Shell::{Common::COMDLG_FILTERSPEC, *}, WindowsAndMessaging::*}}, core::*};

const COLORS: [&str; 8] = ["8B5CF6", "3B82F6", "06B6D4", "22C55E", "EAB308", "F97316", "EF4444", "EC4899"];
const CLASS: PCWSTR = w!("ViewBarSpotifyCustomize");
const EDGE: f64 = 24.0;
const LEFT: f64 = 172.0; // onde comecam os controles

type List = Vec<(&'static str, &'static str)>; // nome na tela, valor no settings.ini
enum Kind {
    Head, Note,
    Choice(&'static str, List),
    Num(&'static str, i32, i32, i32),
    Switch(&'static str),
    Write(&'static str, usize),
    Push(Run),
    Auto, Dots,
}
#[derive(Clone, Copy)]
enum Run { Places, Pick, Restore }
struct Item { kind: Kind, name: &'static str, y: f64, h: f64 }

struct Win {
    hwnd: HWND, g: Gfx, font: String, dark: bool, accent: Rgb, scale: f64, w: f64, h: f64, scroll: f64, total: f64, arrow: ID2D1PathGeometry, check: ID2D1PathGeometry,
    items: Vec<Item>, focus: Option<usize>, keys: bool, drop: Option<(usize, usize)>, drag: Option<usize>, bar: Option<f64>, over: (f64, f64), wait: Vec<(&'static str, Option<String>)>,
}
thread_local!(static WIN: RefCell<Option<Win>> = const { RefCell::new(None) });

fn hwnd() -> Option<HWND> { WIN.with(|w| w.try_borrow().ok().and_then(|w| w.as_ref().map(|w| w.hwnd))) }

/// "Imagem" sem arquivo escolhido, ou escolhida de novo, abre a escolha.
pub fn set_scenery(v: Scenery) {
    let file = settings::text("fundo_imagem").unwrap_or_default();
    if v == Scenery::Image && (Scenery::load() == v || !std::path::Path::new(&file).is_file()) { app::pick() } else { v.save() }
    if let Some(h) = hwnd() { unsafe { let _ = InvalidateRect(Some(h), None, false); } }
}

pub fn pick_image() {
    let file = unsafe {
        (|| -> Result<String> {
            let d: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
            d.SetTitle(&HSTRING::from(t("Choose a picture", "Escolha uma imagem")))?;
            let name = HSTRING::from(t("Pictures", "Imagens"));
            d.SetFileTypes(&[COMDLG_FILTERSPEC { pszName: PCWSTR(name.as_ptr()), pszSpec: w!("*.jpg;*.jpeg;*.png;*.bmp;*.webp;*.gif;*.tif;*.tiff") }])?;
            d.Show(hwnd())?;
            let p = d.GetResult()?.GetDisplayName(SIGDN_FILESYSPATH)?;
            let s = p.to_string().unwrap_or_default();
            CoTaskMemFree(Some(p.0 as _));
            Ok(s)
        })()
    };
    if let Ok(f) = file && !f.is_empty() { settings::set_many(&[("fundo_imagem", Some(&f)), ("fundo_tipo", Some("imagem"))]) }
    if let Some(h) = hwnd() { unsafe { let _ = InvalidateRect(Some(h), None, false); } }
}

fn dword(key: PCWSTR, name: PCWSTR) -> Option<u32> {
    let (mut v, mut n) = (0u32, 4u32);
    unsafe { RegGetValueW(HKEY_CURRENT_USER, key, name, RRF_RT_REG_DWORD, None, Some(&mut v as *mut _ as _), Some(&mut n)).is_ok().then_some(v) }
}

pub fn open() {
    unsafe {
        if let Some(h) = hwnd() {
            if IsIconic(h).as_bool() { let _ = ShowWindow(h, SW_RESTORE); }
            let _ = SetForegroundWindow(h);
            return;
        }
        let Ok(inst) = GetModuleHandleW(None) else { return };
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(proc), hInstance: inst.into(), lpszClassName: CLASS, hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(), ..Default::default() });
        let mut room = RECT::default();
        let _ = SystemParametersInfoW(SPI_GETWORKAREA, 0, Some(&mut room as *mut _ as _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0));
        let title = HSTRING::from(t("View Bar Spotify · Customize", "View Bar Spotify · Personalizar"));
        let Ok(h) = CreateWindowExW(WINDOW_EX_STYLE(0), CLASS, &title, WS_OVERLAPPEDWINDOW, room.left, room.top, 100, 100, None, None, Some(inst.into()), None) else { return };
        let (Ok(g), scale) = (Gfx::new(), GetDpiForWindow(h) as f64 / 96.0) else { let _ = DestroyWindow(h); return };
        let dark = dword(w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"), w!("AppsUseLightTheme")) == Some(0);
        let _ = DwmSetWindowAttribute(h, DWMWA_USE_IMMERSIVE_DARK_MODE, &(dark as i32) as *const _ as _, 4);
        let a = dword(w!("Software\\Microsoft\\Windows\\DWM"), w!("AccentColor")).unwrap_or(0xFFD47800);
        let accent = crate::cover::readable(Rgb(a as u8, (a >> 8) as u8, (a >> 16) as u8), if dark { Rgb(32, 32, 32) } else { WHITE });
        let (Ok(arrow), Ok(check)) = (g.path("M0,0 L4,4 L8,0"), g.path("M0,4 L3.5,7.5 L10,0")) else { let _ = DestroyWindow(h); return };
        let font = g.font(&["Segoe UI Variable Text".into(), "Segoe UI".into()]);
        WIN.set(Some(Win { hwnd: h, g, font, dark, accent, scale, w: 0.0, h: 0.0, scroll: 0.0, total: 0.0, arrow, check, items: items(), focus: None, keys: false, drop: None, drag: None, bar: None, over: (-1.0, -1.0), wait: vec![] }));
        let (w, high) = ((460.0 * scale) as i32, ((820.0 * scale) as i32).min(room.bottom - room.top - 48));
        let _ = SetWindowPos(h, None, room.left + 24, room.top + (room.bottom - room.top - high) / 2, w, high, SWP_NOZORDER);
        let _ = ShowWindow(h, SW_SHOW);
        let _ = SetForegroundWindow(h);
    }
}

mod items;
use items::*;
/// Valor quando o settings.ini nao diz nada.
fn normal(key: &str) -> &'static str { match key { "fundo" => "desligado", "fundo_tipo" => "paisagem", "fundo_ajuste" => "preencher", "fundo_efeito" => "rodizio", _ => "inferiordireito" } }

unsafe extern "system" fn proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if msg == WM_DESTROY { if let Some(w) = WIN.take() { w.flush_all() } return LRESULT(0) }
    let done = WIN.with(|w| w.try_borrow_mut().ok().and_then(|mut w| w.as_mut().and_then(|w| w.handle(msg, wp, lp))));
    done.unwrap_or_else(|| unsafe { DefWindowProcW(h, msg, wp, lp) })
}

impl Win {
    // ---------- ler e gravar ----------

    fn text(&self, key: &str) -> String { self.wait.iter().find(|w| w.0 == key).map_or_else(|| settings::text(key).unwrap_or_default(), |w| w.1.clone().unwrap_or_default()) }
    fn later(&mut self, key: &'static str, v: Option<String>) {
        self.wait.retain(|w| w.0 != key);
        self.wait.push((key, v));
        unsafe { SetTimer(Some(self.hwnd), 1, 80, None); }
    }
    fn flush_all(&self) { if !self.wait.is_empty() { settings::set_many(&self.wait.iter().map(|(k, v)| (*k, v.as_deref())).collect::<Vec<_>>()) } }
    fn flush(&mut self) {
        unsafe { let _ = KillTimer(Some(self.hwnd), 1); }
        self.flush_all();
        let motion = self.wait.iter().any(|w| w.0 == "fundo");
        self.wait.clear();
        if motion { app::keep() }
    }
    fn clear(&mut self, keys: &[&'static str]) { self.wait.clear(); settings::set_many(&keys.iter().map(|k| (*k, None)).collect::<Vec<_>>()) }

    fn index(&self, key: &str, list: &List) -> usize { let v = self.text(key).to_lowercase(); let f = |v: &str| list.iter().position(|l| l.1 == v); f(&v).or_else(|| f(normal(key))).unwrap_or(0) }
    fn number(&self, key: &str, n: i32, min: i32, max: i32) -> i32 { self.text(key).parse::<i32>().map_or(n, |v| v.clamp(min, max)) }

    fn choose(&mut self, i: usize, n: usize) {
        let Kind::Choice(key, list) = &self.items[i].kind else { return };
        let (key, v) = (*key, list[n.min(list.len() - 1)].1);
        if key == "fundo_tipo" { set_scenery(match v { "imagem" => Scenery::Image, "capa" => Scenery::Cover, "original" => Scenery::Original, _ => Scenery::Land }) } else { self.later(key, Some(v.into())) }
    }

    fn slide(&mut self, i: usize, to: i32) {
        let Kind::Num(key, n, min, max) = self.items[i].kind else { return };
        let v = to.clamp(min, max);
        self.later(key, (v != n).then(|| v.to_string()));
    }

    fn write(&mut self, i: usize, s: String) {
        let Kind::Write(key, max) = self.items[i].kind else { return };
        let s: String = s.chars().filter(|c| !c.is_control()).take(max).collect();
        // um codigo pela metade fica guardado como esta; o fundo so aceita o completo
        self.later(key, (!s.trim().is_empty()).then_some(s));
    }

    fn act(&mut self, i: usize) {
        match &self.items[i].kind {
            Kind::Switch(key) => { let key = *key; let on = self.text(key) != "nao"; self.later(key, on.then(|| "nao".into())) }
            Kind::Auto => { let on = self.text("fundo_cor").is_empty(); self.later("fundo_cor", on.then(|| COLORS[0].into())) }
            Kind::Choice(key, list) => { let n = self.index(key, list); self.drop = if self.drop.is_some() { None } else { Some((i, n)) } }
            Kind::Push(Run::Places) => self.clear(&["fundo_lugar", "nome_x", "nome_y"]),
            Kind::Push(Run::Restore) => self.clear(&KEYS),
            Kind::Push(Run::Pick) => app::pick(),
            _ => {}
        }
    }

    // ---------- mouse e teclado ----------

    fn show(&mut self, i: usize) {
        let it = &self.items[i];
        if it.y < self.scroll { self.scroll = it.y - 8.0 }
        if it.y + it.h > self.scroll + self.h - 8.0 { self.scroll = it.y + it.h - self.h + 8.0 }
        self.layout();
    }

    fn handle(&mut self, msg: u32, wp: WPARAM, lp: LPARAM) -> Option<LRESULT> {
        let p = ((lp.0 as i16) as f64 / self.scale, ((lp.0 >> 16) as i16) as f64 / self.scale);
        match msg {
            WM_PAINT => unsafe {
                let mut ps = PAINTSTRUCT::default();
                let dc = BeginPaint(self.hwnd, &mut ps);
                let (w, h) = ((self.w * self.scale).round() as i32, (self.h * self.scale).round() as i32);
                if w > 0 && h > 0 && let Ok(s) = Surface::new(w, h) { self.draw(&s); let _ = BitBlt(dc, 0, 0, w, h, Some(s.dc()), 0, 0, SRCCOPY); }
                let _ = EndPaint(self.hwnd, &ps);
                return Some(LRESULT(0));
            },
            WM_ERASEBKGND => return Some(LRESULT(1)),
            WM_GETMINMAXINFO => { let m = unsafe { &mut *(lp.0 as *mut MINMAXINFO) }; m.ptMinTrackSize = POINT { x: (400.0 * self.scale) as i32, y: (420.0 * self.scale) as i32 }; return Some(LRESULT(0)) }
            WM_SIZE => { (self.w, self.h) = ((lp.0 & 0xFFFF) as f64 / self.scale, ((lp.0 >> 16) & 0xFFFF) as f64 / self.scale); if self.w > 0.0 { self.layout() } }
            WM_DPICHANGED => {
                self.scale = (wp.0 & 0xFFFF) as f64 / 96.0;
                // o novo tamanho chega por WM_SIZE, depois desta mensagem
                let r = unsafe { *(lp.0 as *const RECT) };
                unsafe { let _ = SetWindowPos(self.hwnd, None, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS); let _ = GetClientRect(self.hwnd, &mut RECT::default()); }
            }
            WM_TIMER => self.flush(),
            WM_ACTIVATE => {} // o arrasto do painel e o menu tambem mudam as opcoes
            WM_MOUSEWHEEL => { self.drop = None; self.scroll -= (wp.0 >> 16) as i16 as f64 / 120.0 * 60.0; self.layout() }
            WM_MOUSEMOVE => {
                self.over = p;
                if let Some(i) = self.drag { self.drag_to(i, p.0) }
                if let Some(from) = self.bar { let (_, h) = self.thumb(); self.scroll = (p.1 - from) / (self.h - h).max(1.0) * (self.total - self.h); self.layout() }
                if let Some((i, _)) = self.drop && let Some(n) = self.row(p) { self.drop = Some((i, n)) }
            }
            WM_LBUTTONDOWN => {
                self.keys = false;
                if let Some((i, _)) = self.drop.take() { if let Some(n) = self.row_of(i, p) { self.choose(i, n) } } else if p.0 > self.w - 14.0 && self.total > self.h {
                    let (y, h) = self.thumb();
                    self.bar = Some(if p.1 >= y && p.1 < y + h { p.1 - y } else { h / 2.0 });
                    unsafe { SetCapture(self.hwnd); }
                } else {
                    self.focus = self.at(p);
                    if let Some(i) = self.focus { match self.items[i].kind {
                        Kind::Num(..) => { self.drag = Some(i); unsafe { SetCapture(self.hwnd); } self.drag_to(i, p.0) }
                        Kind::Dots => { let (x, _, w, _) = self.control(i); self.later("fundo_cor", Some(COLORS[(((p.0 - x) / (w / 8.0)) as usize).min(7)].into())) }
                        Kind::Push(_) => {}
                        _ => self.act(i),
                    } }
                }
            }
            WM_LBUTTONUP => {
                if self.drag.take().is_some() | self.bar.take().is_some() { unsafe { let _ = ReleaseCapture(); } }
                else if let Some(i) = self.focus && matches!(self.items[i].kind, Kind::Push(_)) && self.at(p) == Some(i) { self.act(i); self.focus = None }
            }
            WM_CAPTURECHANGED => (self.drag, self.bar) = (None, None),
            WM_KEYDOWN => self.key(wp.0 as u16),
            WM_CHAR => {
                let c = char::from_u32(wp.0 as u32)?;
                if let Some(i) = self.focus && let Kind::Write(key, _) = self.items[i].kind {
                    let mut s = self.text(key);
                    match c { '\u{8}' => { s.pop(); } '\u{16}' => s += &paste(), c if c.is_control() => return Some(LRESULT(0)), c => s.push(c) }
                    self.write(i, s);
                }
            }
            _ => return None,
        }
        unsafe { let _ = InvalidateRect(Some(self.hwnd), None, false); }
        if msg == WM_ACTIVATE { None } else { Some(LRESULT(0)) }
    }

    fn row_of(&self, i: usize, p: (f64, f64)) -> Option<usize> {
        let Kind::Choice(_, list) = &self.items[i].kind else { return None };
        let (x, y, w, h) = self.list_rect(i, list.len());
        (p.0 >= x && p.0 < x + w && p.1 >= y + 4.0 && p.1 < y + h - 4.0).then_some(((p.1 - y - 4.0) / 32.0) as usize)
    }
    fn row(&self, p: (f64, f64)) -> Option<usize> { self.row_of(self.drop?.0, p) }

    fn drag_to(&mut self, i: usize, x: f64) {
        let Kind::Num(_, _, min, max) = self.items[i].kind else { return };
        let (rx, rw) = self.rail(i);
        self.slide(i, min + ((x - rx) / rw * (max - min) as f64).round() as i32);
    }

    fn key(&mut self, k: u16) {
        let k = VIRTUAL_KEY(k);
        if let Some((i, n)) = self.drop {
            let Kind::Choice(_, list) = &self.items[i].kind else { return };
            let last = list.len() - 1;
            match k { VK_UP => self.drop = Some((i, n.saturating_sub(1))), VK_DOWN => self.drop = Some((i, (n + 1).min(last))), VK_RETURN | VK_SPACE => { self.drop = None; self.choose(i, n) } VK_ESCAPE | VK_TAB => self.drop = None, _ => {} }
            return;
        }
        match k {
            VK_TAB => {
                let back = unsafe { GetKeyState(VK_SHIFT.0 as i32) } < 0;
                let n = self.items.len();
                let mut i = self.focus.unwrap_or(if back { 0 } else { n - 1 });
                loop { i = (i + if back { n - 1 } else { 1 }) % n; if !matches!(self.items[i].kind, Kind::Head | Kind::Note | Kind::Dots) { break } }
                (self.focus, self.keys) = (Some(i), true);
                self.show(i);
            }
            VK_PRIOR | VK_NEXT => { self.scroll += if k == VK_NEXT { self.h * 0.8 } else { -self.h * 0.8 }; self.layout() }
            _ => if let Some(i) = self.focus { match (&self.items[i].kind, k) {
                (Kind::Num(key, n, min, max), VK_LEFT | VK_RIGHT) => { let v = self.number(key, *n, *min, *max); self.slide(i, v + if k == VK_RIGHT { 1 } else { -1 }) }
                (Kind::Choice(key, list), VK_LEFT | VK_RIGHT) => { let n = self.index(key, list); self.choose(i, if k == VK_RIGHT { n + 1 } else { n.saturating_sub(1) }) }
                (Kind::Write(..), _) => {}
                (_, VK_SPACE | VK_RETURN) => self.act(i),
                _ => {}
            } },
        }
    }
}

fn paste() -> String {
    unsafe {
        if OpenClipboard(None).is_err() { return String::new() }
        let s = GetClipboardData(CF_UNICODETEXT.0 as u32).ok().and_then(|h| {
            let g = HGLOBAL(h.0);
            let p = GlobalLock(g) as *const u16;
            if p.is_null() { return None }
            let n = (0..GlobalSize(g) / 2).take(200).take_while(|i| *p.add(*i) != 0).count();
            let s = String::from_utf16_lossy(std::slice::from_raw_parts(p, n));
            let _ = GlobalUnlock(g);
            Some(s)
        });
        let _ = CloseClipboard();
        s.unwrap_or_default()
    }
}

mod layout;
