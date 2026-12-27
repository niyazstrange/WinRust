//! Win32 click-through colored accent border overlays and zero-idle tracking
//! for Always-on-Top pinned windows.
//! All state lives on the bar's UI thread (same thread as WinEvent hook and timer).

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::{
        Dwm::DwmGetWindowAttribute,
        Gdi::*,
    },
    System::LibraryLoader::GetModuleHandleW,
    UI::{
        Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent},
        HiDpi::GetDpiForWindow,
        WindowsAndMessaging::*,
    },
};
use super::logic::{
    PinState, border_window_rect, can_pin_window, format_pin_list, log_line, parse_pin_list,
    pins_path, should_show_overlay,
};

const OVERLAY_CLASS: &str = "topbar_ontop_border";
const DWMWA_EXTENDED_FRAME_BOUNDS: u32 = 9;
const DWMWA_CLOAKED: u32 = 14;
const EVENT_OBJECT_LOCATIONCHANGE: u32 = 0x800B;
const WINEVENT_OUTOFCONTEXT: u32 = 0;
const WINEVENT_SKIPOWNPROCESS: u32 = 2;
const OBJID_WINDOW: i32 = 0;
const CHILDID_SELF: i32 = 0;
const RGN_DIFF: i32 = 4;
const TRACK_MS: u32 = 250;
const BASE_THICKNESS: i32 = 3;
const FALLBACK_ACCENT: u32 = 0x00F8_BD38; // COLORREF BGR for #38BDF8 sky blue

struct Overlay {
    hwnd: HWND,
    last_rect: [i32; 4],
    visible: bool,
}

thread_local! {
    static CLASS_READY: Cell<bool> = const { Cell::new(false) };
    static STATE: RefCell<PinState> = RefCell::new(PinState::default());
    static OVERLAYS: RefCell<HashMap<isize, Overlay>> = RefCell::new(HashMap::new());
    static HOOK: Cell<usize> = const { Cell::new(0) };
    static TIMER_ID: Cell<usize> = const { Cell::new(0) };
}

fn accent_color() -> u32 {
    let c = winrust_common::style::pal().accent;
    if c == 0 { FALLBACK_ACCENT } else { c }
}

unsafe extern "system" fn overlay_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_ERASEBKGND => 1,
        WM_NCHITTEST => HTTRANSPARENT as isize,
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = zeroed();
            let dc = BeginPaint(hwnd, &mut ps);
            let mut rc: RECT = zeroed();
            if GetClientRect(hwnd, &mut rc) != 0 {
                let brush = CreateSolidBrush(accent_color());
                if !brush.is_null() {
                    FillRect(dc, &rc, brush);
                    DeleteObject(brush as _);
                }
            }
            EndPaint(hwnd, &ps);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

unsafe fn ensure_class() -> bool {
    if CLASS_READY.get() {
        return true;
    }
    let class = crate::wide(OVERLAY_CLASS);
    let wc = WNDCLASSW {
        lpfnWndProc: Some(overlay_proc),
        hInstance: GetModuleHandleW(null()),
        lpszClassName: class.as_ptr(),
        ..zeroed()
    };
    if RegisterClassW(&wc) == 0 && GetLastError() != ERROR_CLASS_ALREADY_EXISTS {
        log_line(&format!("overlay register_class failed err={}", GetLastError()));
        return false;
    }
    CLASS_READY.set(true);
    true
}

unsafe fn window_class(hwnd: HWND) -> String {
    let mut buf = [0u16; 96];
    let n = GetClassNameW(hwnd, buf.as_mut_ptr(), buf.len() as i32).max(0) as usize;
    String::from_utf16_lossy(&buf[..n])
}

unsafe fn window_frame(hwnd: HWND) -> RECT {
    let mut rc: RECT = zeroed();
    let hr = DwmGetWindowAttribute(
        hwnd,
        DWMWA_EXTENDED_FRAME_BOUNDS,
        (&mut rc as *mut RECT).cast(),
        size_of::<RECT>() as u32,
    );
    if hr != 0 {
        GetWindowRect(hwnd, &mut rc);
    }
    rc
}

unsafe fn is_cloaked(hwnd: HWND) -> bool {
    let mut cloaked = 0u32;
    DwmGetWindowAttribute(hwnd, DWMWA_CLOAKED, (&mut cloaked as *mut u32).cast(), 4) == 0 && cloaked != 0
}

unsafe fn border_thickness(target: HWND) -> i32 {
    let dpi = GetDpiForWindow(target).max(96) as f32 / 96.0;
    (BASE_THICKNESS as f32 * dpi).round().max(2.0) as i32
}

unsafe fn create_overlay() -> HWND {
    if !ensure_class() {
        return null_mut();
    }
    let class = crate::wide(OVERLAY_CLASS);
    let ex = WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST;
    let hw = CreateWindowExW(ex, class.as_ptr(), null(), WS_POPUP, 0, 0, 1, 1, null_mut(), null_mut(), GetModuleHandleW(null()), null());
    if !hw.is_null() {
        SetLayeredWindowAttributes(hw, 0, 235, LWA_ALPHA);
    } else {
        log_line(&format!("overlay create failed err={}", GetLastError()));
    }
    hw
}

unsafe fn apply_hollow_region(ov: HWND, w: i32, h: i32, th: i32) {
    let outer = CreateRectRgn(0, 0, w, h);
    if outer.is_null() {
        return;
    }
    let inner = CreateRectRgn(th, th, (w - th).max(th), (h - th).max(th));
    if !inner.is_null() {
        CombineRgn(outer, outer, inner, RGN_DIFF);
        DeleteObject(inner as _);
    }
    // Windows owns `outer` on success.
    if SetWindowRgn(ov, outer, 1) == 0 {
        DeleteObject(outer as _);
    }
}

unsafe fn sync_one(target: isize) -> bool {
    let h = target as HWND;
    let valid = IsWindow(h) != 0;
    if !valid {
        return false;
    }
    let rc = window_frame(h);
    let show = should_show_overlay(true, IsWindowVisible(h) != 0, IsIconic(h) != 0, is_cloaked(h), [rc.left, rc.top, rc.right, rc.bottom]);
    let th = border_thickness(h);
    let next = if show { border_window_rect([rc.left, rc.top, rc.right, rc.bottom], th) } else { None };
    OVERLAYS.with_borrow_mut(|map| {
        let Some(ov) = map.get_mut(&target) else { return };
        let Some([x, y, w, hh]) = next else {
            if ov.visible {
                ShowWindow(ov.hwnd, SW_HIDE);
                ov.visible = false;
            }
            return;
        };
        let resized = ov.last_rect[2] != w || ov.last_rect[3] != hh;
        let moved = ov.last_rect != [x, y, w, hh];
        if moved || !ov.visible {
            if resized {
                apply_hollow_region(ov.hwnd, w, hh, th);
            }
            SetWindowPos(ov.hwnd, HWND_TOPMOST, x, y, w, hh, SWP_NOACTIVATE | SWP_SHOWWINDOW);
            if resized || !ov.visible {
                InvalidateRect(ov.hwnd, null(), 0);
            }
            ov.last_rect = [x, y, w, hh];
            ov.visible = true;
        }
    });
    true
}

unsafe fn persist_pins() {
    let Some(path) = pins_path() else { return };
    let pins = STATE.with_borrow(|s| s.snapshot());
    if pins.is_empty() {
        let _ = std::fs::remove_file(path);
        return;
    }
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(path, format_pin_list(&pins));
}

unsafe extern "system" fn win_event_cb(_hook: HWINEVENTHOOK, _event: u32, hwnd: HWND, id_obj: i32, id_child: i32, _tid: u32, _ms: u32) {
    if hwnd.is_null() || id_obj != OBJID_WINDOW || id_child != CHILDID_SELF {
        return;
    }
    let key = hwnd as isize;
    if STATE.with_borrow(|s| s.contains(key)) {
        sync_one(key);
    }
}

unsafe extern "system" fn timer_cb(_hwnd: HWND, _msg: u32, _id: usize, _time: u32) {
    let pins = STATE.with_borrow(|s| s.snapshot());
    let mut dead = Vec::new();
    for key in pins {
        if !sync_one(key) {
            dead.push(key);
        }
    }
    if !dead.is_empty() {
        for key in dead {
            remove_overlay(key);
            STATE.with_borrow_mut(|s| s.remove(key));
            log_line(&format!("prune closed hwnd=0x{:x}", key as usize));
        }
        persist_pins();
        sync_tracking();
    }
}

unsafe fn sync_tracking() {
    let active = STATE.with_borrow(|s| s.needs_tracking());
    if active {
        if HOOK.get() == 0 {
            let h = SetWinEventHook(EVENT_OBJECT_LOCATIONCHANGE, EVENT_OBJECT_LOCATIONCHANGE, null_mut(), Some(win_event_cb), 0, 0, WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS);
            HOOK.set(h as usize);
        }
        if TIMER_ID.get() == 0 {
            let id = SetTimer(null_mut(), 0, TRACK_MS, Some(timer_cb));
            TIMER_ID.set(id);
        }
    } else {
        let h = HOOK.replace(0);
        if h != 0 {
            UnhookWinEvent(h as HWINEVENTHOOK);
        }
        let id = TIMER_ID.replace(0);
        if id != 0 {
            KillTimer(null_mut(), id);
        }
    }
}

unsafe fn remove_overlay(key: isize) {
    if let Some(ov) = OVERLAYS.with_borrow_mut(|m| m.remove(&key)) {
        if !ov.hwnd.is_null() && IsWindow(ov.hwnd) != 0 {
            DestroyWindow(ov.hwnd);
        }
    }
}

pub(super) unsafe fn toggle_active(bar: HWND) {
    let fg = GetForegroundWindow();
    if fg.is_null() {
        log_line("toggle skipped reason=no_foreground");
        return;
    }
    let (mut fg_pid, mut bar_pid) = (0u32, 0u32);
    GetWindowThreadProcessId(fg, &mut fg_pid);
    GetWindowThreadProcessId(bar, &mut bar_pid);
    let cls = window_class(fg);
    if !can_pin_window(IsWindow(fg) != 0, IsWindowVisible(fg) != 0, fg_pid == bar_pid, &cls) {
        log_line(&format!("toggle skipped reason=excluded own={}", fg_pid == bar_pid));
        return;
    }
    let key = fg as isize;
    let now_pinned = STATE.with_borrow_mut(|s| s.toggle(key));
    let insert_after = if now_pinned { HWND_TOPMOST } else { HWND_NOTOPMOST };
    let ok = SetWindowPos(fg, insert_after, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE) != 0;
    let err = if ok { 0 } else { GetLastError() };
    if !ok {
        STATE.with_borrow_mut(|s| { s.toggle(key); });
        log_line(&format!("toggle failed hwnd=0x{:x} target_pinned={now_pinned} err={err}", key as usize));
        return;
    }
    if now_pinned {
        let ov_hw = create_overlay();
        if !ov_hw.is_null() {
            OVERLAYS.with_borrow_mut(|m| { m.insert(key, Overlay { hwnd: ov_hw, last_rect: [0; 4], visible: false }); });
            sync_one(key);
        }
    } else {
        remove_overlay(key);
    }
    persist_pins();
    sync_tracking();
    log_line(&format!("toggle hwnd=0x{:x} pinned={now_pinned} err=0", key as usize));
}

pub(super) unsafe fn unpin_all() {
    let pins = STATE.with_borrow_mut(|s| s.drain());
    for key in &pins {
        remove_overlay(*key);
        let h = *key as HWND;
        if IsWindow(h) != 0 {
            SetWindowPos(h, HWND_NOTOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
        }
    }
    let leftover: Vec<isize> = OVERLAYS.with_borrow_mut(|m| m.drain().map(|(_, v)| v.hwnd as isize).collect());
    for oh in leftover {
        if oh != 0 && IsWindow(oh as HWND) != 0 {
            DestroyWindow(oh as HWND);
        }
    }
    sync_tracking();
    persist_pins();
    if !pins.is_empty() {
        log_line(&format!("unpin_all count={}", pins.len()));
    }
}

/// Fallback used by `topbar.exe --restore` to clear any HWNDs left pinned by a crashed bar.
pub(super) unsafe fn restore_persisted_pins() {
    let Some(path) = pins_path() else { return };
    let Ok(text) = std::fs::read_to_string(&path) else { return };
    let pins = parse_pin_list(&text);
    for key in &pins {
        let h = *key as HWND;
        if IsWindow(h) != 0 {
            SetWindowPos(h, HWND_NOTOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
        }
    }
    let _ = std::fs::remove_file(&path);
    if !pins.is_empty() {
        log_line(&format!("restore_persisted count={}", pins.len()));
    }
}
