use super::*;

pub(crate) unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        appearance::refresh(hwnd, msg);
        match msg {
            WM_ENDSESSION if wp != 0 => winrust_common::night_light::shutdown(),
            WM_DISPLAYCHANGE | WM_DEVICECHANGE | WM_SETTINGCHANGE => frame::forget_rate(),
            WM_SIZE if !mini::active() && wp as u32 == SIZE_MINIMIZED => {
                // There may be no final paint to stop the animation thread.
                // Leave the display rollback countdown and operation timeouts alone.
                frame::set_animating(hwnd, 60, false);
                KillTimer(hwnd, 2);
                bt::stop(); // nobody sees what it finds; the list stays for when the window is back
                PAUSED_POLL.set(true);
            }
            WM_SIZE if !mini::active() && PAUSED_POLL.replace(false) => {
                // Refresh once after restore. The handler restores its 4 s interval.
                SetTimer(hwnd, 2, 50, None);
            }
            _ => {}
        }
        if let Some(r) = mini::message(hwnd, msg, wp, lp) { return r; }
        if let Some(r) = chrome::message(hwnd, msg, wp, lp) {
            return r;
        }
        let r = handle(hwnd, msg, wp, lp);
        if !quiet(msg, wp) { stale(); }
        r
    }
}
