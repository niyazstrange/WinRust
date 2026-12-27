//! Floating bottom-right Screenshot Shelf overlay card (clean-room MIT / Apache-2.0):
//! thumbnail preview, pixel dimensions, Copy (`C`/`Enter`), Save (`S`), Pin (`P`),
//! Dismiss (`Esc`/`X`), 10 s auto-dismiss pausing on hover, and `--snap` CLI trigger.

use super::shelf_capture::{Captured, capture_primary, copy_dib_to_clipboard};
use super::shelf_draw::{hit_btn, paint};
use super::shelf_store::{self, debug_log, parse_cli_snap, shelf_rect};
use std::cell::RefCell;
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::{Dwm::DwmSetWindowAttribute, Gdi::InvalidateRect},
    System::LibraryLoader::GetModuleHandleW,
    UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};

const CARD_W: i32 = 328;
const CARD_H: i32 = 246;
const MARGIN: i32 = 16;
const TICK_TIMER: usize = 71;
const TICK_MS: u32 = 250;
const AUTO_DISMISS_MS: u32 = 10_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Btn { Close, Copy, Save, Pin }

pub(super) struct ShelfState {
    pub(super) hwnd: HWND,
    pub(super) bar: HWND,
    pub(super) cap: Captured,
    pub(super) pinned: bool,
    pub(super) hovered: bool,
    pub(super) hot: Option<Btn>,
    pub(super) tracking: bool,
    pub(super) remaining_ms: u32,
    pub(super) status: Option<(&'static str, u32)>,
    pub(super) standalone: bool,
}

thread_local! {
    pub(super) static STATE: RefCell<Option<ShelfState>> = const { RefCell::new(None) };
    static READY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
static STANDALONE_DONE: AtomicBool = AtomicBool::new(false);

pub(crate) fn init_log() {
    let dir = shelf_store::cache_dir().map(|d| d.display().to_string()).unwrap_or_else(|| "<unset>".into());
    debug_log(&format!("snap::init cache_dir={dir}"));
}

/// Handles `topbar.exe --snap`: posts `SNAP_SHOT` to the running bar, or runs a
/// standalone one-shot capture + shelf card if no bar is running.
pub(crate) unsafe fn handle_cli(argv: &[String]) -> bool {
    if !parse_cli_snap(argv) { return false; }
    let hw = FindWindowW(crate::wide("topbar").as_ptr(), null());
    if !hw.is_null() {
        let posted = PostMessageW(hw, crate::SNAP_SHOT, 0, 0) != 0;
        debug_log(&format!("cli --snap target=found posted={posted} err={}", if posted { 0 } else { GetLastError() }));
        if !posted { std::process::exit(1); }
        return true;
    }
    debug_log("cli --snap target=missing mode=standalone");
    crate::startup::init_dpi_awareness();
    let s = crate::main_bar_scale();
    crate::SCALE.set(s);
    crate::SCALE_BITS.store(s.to_bits(), Relaxed);
    STANDALONE_DONE.store(false, Relaxed);
    if !open_shelf(null_mut(), true) { std::process::exit(1); }
    let mut m: MSG = zeroed();
    while !STANDALONE_DONE.load(Relaxed) && winrust_common::msg::next(&mut m) {
        TranslateMessage(&m);
        DispatchMessageW(&m);
    }
    true
}

pub(crate) unsafe fn show_capture(bar: HWND) {
    let _ = open_shelf(bar, false);
}

unsafe fn open_shelf(bar: HWND, standalone: bool) -> bool {
    let pinned_name = STATE.with_borrow(|s| s.as_ref().filter(|st| st.pinned).map(|st| st.cap.filename.clone()));
    let Some(cap) = capture_primary(pinned_name.as_deref()) else { return false };
    close_shelf();
    let hi = GetModuleHandleW(null());
    let cls = crate::wide("WinRustSnapShelf");
    if !READY.replace(true) {
        let wc = WNDCLASSW { lpfnWndProc: Some(wnd_proc), hInstance: hi, hCursor: LoadCursorW(null_mut(), IDC_ARROW), lpszClassName: cls.as_ptr(), ..zeroed() };
        if RegisterClassW(&wc) == 0 {
            debug_log(&format!("shelf RegisterClassW err={}", GetLastError()));
        }
    }
    let work = primary_work_rect();
    let (x, y, w, h) = shelf_rect(work, crate::sc(CARD_W), crate::sc(CARD_H), crate::sc(MARGIN));
    let ex = WS_EX_TOPMOST | WS_EX_TOOLWINDOW | if standalone { 0 } else { WS_EX_NOACTIVATE };
    let hw = CreateWindowExW(ex, cls.as_ptr(), null(), WS_POPUP, x, y, w, h, null_mut(), null_mut(), hi, null());
    if hw.is_null() {
        debug_log(&format!("shelf CreateWindowExW failed err={}", GetLastError()));
        return false;
    }
    let dark: i32 = (!crate::style().light()) as i32;
    let _ = DwmSetWindowAttribute(hw, 20, (&dark as *const i32).cast(), 4);
    let corner: i32 = if crate::style().square() { 1 } else { 2 };
    let _ = DwmSetWindowAttribute(hw, 33, (&corner as *const i32).cast(), 4);
    let border = crate::pal().line;
    let _ = DwmSetWindowAttribute(hw, 34, (&border as *const u32).cast(), 4);
    STATE.set(Some(ShelfState {
        hwnd: hw, bar, cap, pinned: false, hovered: false, hot: None, tracking: false,
        remaining_ms: AUTO_DISMISS_MS, status: None, standalone,
    }));
    ShowWindow(hw, if standalone { SW_SHOW } else { SW_SHOWNOACTIVATE });
    SetTimer(hw, TICK_TIMER, TICK_MS, None);
    InvalidateRect(hw, null(), 0);
    debug_log(&format!("shelf open x={x} y={y} w={w} h={h} standalone={standalone}"));
    true
}

unsafe fn primary_work_rect() -> [i32; 4] {
    let mut rc: RECT = zeroed();
    if SystemParametersInfoW(SPI_GETWORKAREA, 0, (&mut rc as *mut RECT).cast(), 0) != 0 {
        [rc.left, rc.top, rc.right, rc.bottom]
    } else {
        [0, 0, GetSystemMetrics(SM_CXSCREEN).max(640), GetSystemMetrics(SM_CYSCREEN).max(480)]
    }
}

unsafe fn close_shelf() {
    if let Some(st) = STATE.take() {
        KillTimer(st.hwnd, TICK_TIMER);
        DestroyWindow(st.hwnd);
        if st.standalone { STANDALONE_DONE.store(true, Relaxed); }
    }
}

unsafe fn do_action(hw: HWND, btn: Btn) {
    match btn {
        Btn::Close => close_shelf(),
        Btn::Copy => {
            let info = STATE.with_borrow(|s| s.as_ref().map(|st| (if st.bar.is_null() { st.hwnd } else { st.bar }, st.cap.dib.clone())));
            if let Some((owner, dib)) = info {
                let ok = copy_dib_to_clipboard(owner, &dib);
                let msg = if ok { winrust_common::t!("Скопировано", "Copied", tw: "已複製") } else { winrust_common::t!("Ошибка", "Failed", tw: "失敗") };
                STATE.with_borrow_mut(|s| if let Some(st) = s.as_mut() { st.status = Some((msg, 2000)); });
                InvalidateRect(hw, null(), 0);
            }
        }
        Btn::Save => {
            let info = STATE.with_borrow(|s| s.as_ref().map(|st| (st.cap.path.clone(), st.cap.filename.clone())));
            if let Some((src, name)) = info {
                let res = shelf_store::save_to_pictures(&src, &name);
                let msg = match &res {
                    Ok(_) => { debug_log("shelf save ok"); winrust_common::t!("Сохранено", "Saved", tw: "已儲存") }
                    Err(e) => { debug_log(&format!("shelf save err={e}")); winrust_common::t!("Ошибка", "Failed", tw: "失敗") }
                };
                STATE.with_borrow_mut(|s| if let Some(st) = s.as_mut() { st.status = Some((msg, 2500)); });
                InvalidateRect(hw, null(), 0);
            }
        }
        Btn::Pin => {
            STATE.with_borrow_mut(|s| if let Some(st) = s.as_mut() {
                st.pinned = !st.pinned;
                st.remaining_ms = AUTO_DISMISS_MS;
                debug_log(&format!("shelf pin={}", st.pinned));
            });
            InvalidateRect(hw, null(), 0);
        }
    }
}

unsafe extern "system" fn wnd_proc(hw: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_ERASEBKGND => 1,
        WM_MOUSEACTIVATE => MA_NOACTIVATE as LRESULT,
        WM_PAINT => { paint(hw); 0 }
        WM_MOUSEMOVE => {
            let (x, y) = ((lp & 0xffff) as i16 as i32, ((lp >> 16) & 0xffff) as i16 as i32);
            let mut cr: RECT = zeroed();
            GetClientRect(hw, &mut cr);
            let hot = hit_btn(cr.right, cr.bottom, x, y);
            let repaint = STATE.with_borrow_mut(|s| {
                let Some(st) = s.as_mut() else { return false };
                if !st.tracking {
                    let mut tme = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: hw, dwHoverTime: 0 };
                    TrackMouseEvent(&mut tme);
                    st.tracking = true;
                }
                let changed = st.hot != hot || !st.hovered;
                st.hovered = true;
                st.hot = hot;
                changed
            });
            if repaint { InvalidateRect(hw, null(), 0); }
            0
        }
        crate::WM_MOUSELEAVE => {
            STATE.with_borrow_mut(|s| if let Some(st) = s.as_mut() { st.tracking = false; st.hovered = false; st.hot = None; });
            InvalidateRect(hw, null(), 0);
            0
        }
        WM_LBUTTONUP => {
            let (x, y) = ((lp & 0xffff) as i16 as i32, ((lp >> 16) & 0xffff) as i16 as i32);
            let mut cr: RECT = zeroed();
            GetClientRect(hw, &mut cr);
            if let Some(b) = hit_btn(cr.right, cr.bottom, x, y) { do_action(hw, b); }
            0
        }
        WM_KEYDOWN => {
            match wp as u16 {
                VK_ESCAPE => close_shelf(),
                0x43 | VK_RETURN => do_action(hw, Btn::Copy),
                0x53 => do_action(hw, Btn::Save),
                0x50 => do_action(hw, Btn::Pin),
                _ => {}
            }
            0
        }
        WM_TIMER if wp == TICK_TIMER => {
            let (close, repaint) = STATE.with_borrow_mut(|s| {
                let Some(st) = s.as_mut() else { return (false, false) };
                let mut rep = false;
                if let Some((m, left)) = st.status {
                    if left <= TICK_MS { st.status = None; rep = true; } else { st.status = Some((m, left - TICK_MS)); }
                }
                if st.pinned || st.hovered { return (false, rep); }
                let prev_s = st.remaining_ms.div_ceil(1000);
                st.remaining_ms = st.remaining_ms.saturating_sub(TICK_MS);
                if st.remaining_ms == 0 { return (true, false); }
                (false, rep || st.remaining_ms.div_ceil(1000) != prev_s)
            });
            if close { close_shelf(); } else if repaint { InvalidateRect(hw, null(), 0); }
            0
        }
        WM_DESTROY => {
            STATE.with_borrow_mut(|s| if s.as_ref().is_some_and(|st| st.hwnd == hw) { *s = None; });
            0
        }
        _ => DefWindowProcW(hw, msg, wp, lp),
    }
}
