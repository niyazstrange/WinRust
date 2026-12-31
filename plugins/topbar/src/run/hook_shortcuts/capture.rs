use super::*;

pub(super) unsafe fn handle_capture_shortcuts(k: &KBDLLHOOKSTRUCT, cur: u32, down0: bool) -> bool {
    if crate::snip::records(opt(Opt::NoSnip) != 0, sc::cached(Action::BarRecord), cur, k.vkCode) {
        if down0 && WIN_HELD.swap(k.vkCode, Relaxed) != k.vkCode {
            if cur & sc::MOD_WIN != 0 {
                suppress_start();
            } else {
                WIN_ALONE.store(false, Relaxed);
                if cur & sc::MOD_ALT != 0 {
                    queue_mask(0);
                }
            }
            PostMessageW(BAR.load(Relaxed) as HWND, SNIP, 6, 0);
        }
        return true;
    }
    let capture = crate::snip::owned(
        opt(Opt::NoSnip) != 0,
        crate::snip::external_capture_running(),
        EXPLORER_UP.load(Relaxed),
        opt(Opt::ShotAlways) != 0,
        sc::cached(Action::BarScreenshot),
        sc::cached(Action::BarSnip),
        cur,
        k.vkCode,
        down0,
    );
    // ShareX owns PrtSc while it runs (#1079); the process list is read only on that key press
    if let Some(capture) = capture.filter(|_| k.vkCode != VK_SNAPSHOT as u32 || !winrust_common::proc::list().iter().any(|(_, n)| n.eq_ignore_ascii_case("ShareX.exe"))) {
        if down0 && WIN_HELD.swap(k.vkCode, Relaxed) != k.vkCode {
            if cur & sc::MOD_WIN != 0 {
                // a key between Win down and up, so Windows does not open Start on release (the same key keeps a
                // released Alt from opening the window's menu)
                suppress_start();
            } else {
                WIN_ALONE.store(false, Relaxed);
                if cur & sc::MOD_ALT != 0 {
                    // a key between Alt down and up, so Windows does not open the window's menu on release
                    queue_mask(0);
                }
            }
            let wp = match capture {
                crate::snip::Snip::Region => 0,
                crate::snip::Snip::Screen => 1,
                crate::snip::Snip::Window => 3,
            };
            // WIN_HELD above filters repeats until key-up. Identify the binding for this overlay.
            PostMessageW(BAR.load(Relaxed) as HWND, SNIP, wp, k.vkCode as LPARAM);
        }
        return true;
    }
    false
}
