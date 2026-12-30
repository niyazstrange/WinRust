//! Keep ordinary windows at Smooth's desktop integrity level. Elevated actions,
//! including the explicit restart as administrator, still use the normal UAC path.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Launch {
    Here,
    SessionUser,
    Scheduled,
}

pub(super) fn launch(smooth: bool, admin: bool, redirected: bool, handed_off: bool) -> Launch {
    match (smooth, admin, redirected, handed_off) {
        (_, _, _, true) => Launch::Here, // even if UAC is disabled and the desktop itself is elevated
        (true, true, true, _) => Launch::SessionUser,
        (false, false, _, _) => Launch::Scheduled,
        _ => Launch::Here,
    }
}

#[cfg(windows)]
pub(super) fn smooth_running() -> bool {
    use winapi::um::winuser::FindWindowW;
    // Only the current interactive desktop counts, not a different RDP session.
    let host: Vec<_> = "SmoothShellHost".encode_utf16().chain([0]).collect();
    unsafe { !FindWindowW(host.as_ptr(), std::ptr::null()).is_null() }
}

/// Ctrl+Shift+Esc can start the IFEO replacement elevated. Preserve its taskmgr
/// arguments (including /startup) without bouncing back to the scheduled task.
#[cfg(windows)]
pub(super) fn handoff(args: &[String]) -> bool {
    let mut child = vec!["--session-user"];
    child.extend(args.iter().map(String::as_str));
    std::env::current_exe().is_ok_and(|exe| winrust_common::launch::session_user_args(&exe, &child))
}

#[test]
fn smooth_keeps_regular_windows_on_the_desktop() {
    use Launch::*;
    assert_eq!(launch(true, false, false, false), Here);
    assert_eq!(launch(true, false, true, false), Here);
    assert_eq!(launch(true, true, true, false), SessionUser);
    assert_eq!(launch(true, true, false, false), Here); // explicit admin
    assert_eq!(launch(false, false, false, false), Scheduled);
    for admin in [true, false] {
        for smooth in [true, false] {
            assert_eq!(launch(smooth, admin, true, true), Here);
        }
    }
}
