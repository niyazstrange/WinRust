//! Always-on-Top Pin (`Ctrl+Alt+A` fallback or `topbar.exe --ontop`):
//! toggles `HWND_TOPMOST` / `HWND_NOTOPMOST` on the active non-shell window and
//! draws a thin, click-through accent border overlay that stops tracking when
//! no windows are pinned (zero idle CPU burn).

use std::ptr::{null, null_mut};
use windows_sys::Win32::{
    Foundation::{GetLastError, HWND},
    UI::WindowsAndMessaging::{
        ChangeWindowMessageFilterEx, FindWindowW, MSGFLT_ALLOW, PostMessageW, SMTO_ABORTIFHUNG,
        SendMessageTimeoutW, WM_APP,
    },
};

mod border;
mod logic;
mod overlay;

use logic::{CliAction, log_line, parse_cli};

pub(crate) const MSG: u32 = WM_APP + 93;
pub(crate) const WP_UNPIN_ALL: usize = 1;

/// Allows CLI/unelevated `MSG` delivery through UIPI and logs initialization.
pub(crate) unsafe fn init(bar: HWND) {
    let ok = ChangeWindowMessageFilterEx(bar, MSG, MSGFLT_ALLOW, null_mut()) != 0;
    let err = if ok { 0 } else { GetLastError() };
    log_line(&format!("init uipi_ok={ok} err={err}"));
}

/// Logs hotkey trigger origin without recording any window title.
pub(crate) fn log_hook() {
    log_line("hook trigger src=Ctrl+Alt+A");
}

/// Handles `topbar.exe --ontop` (exits after posting) and pre-cleans pins on `--restore`
/// (returns `false` so `guard::handle_cli` proceeds with normal restore).
pub(crate) unsafe fn handle_cli(argv: &[String]) -> bool {
    match parse_cli(argv) {
        CliAction::None => false,
        CliAction::Restore => {
            let hw = FindWindowW(crate::wide("topbar").as_ptr(), null());
            if !hw.is_null() {
                let mut res = 0usize;
                SendMessageTimeoutW(hw, MSG, WP_UNPIN_ALL, 0, SMTO_ABORTIFHUNG, 500, &mut res);
            }
            overlay::restore_persisted_pins();
            false
        }
        CliAction::Toggle => {
            let hw = FindWindowW(crate::wide("topbar").as_ptr(), null());
            if hw.is_null() {
                log_line("cli --ontop target=missing");
                std::process::exit(1);
            }
            let posted = PostMessageW(hw, MSG, 0, 0) != 0;
            let err = if posted { 0 } else { GetLastError() };
            log_line(&format!("cli --ontop target=found posted={posted} err={err}"));
            if !posted {
                std::process::exit(1);
            }
            true
        }
    }
}

pub(crate) unsafe fn toggle_foreground(bar: HWND) {
    overlay::toggle_active(bar);
}

pub(crate) unsafe fn shutdown() {
    overlay::unpin_all();
}
