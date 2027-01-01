use super::*;

pub(super) fn signal_events_with(names: &[&str], mut signal: impl FnMut(&str) -> bool) -> usize {
    names.iter().filter(|name| signal(name)).count()
}

/// Signals Winlogon that the shell has finished starting so the logon screen / startup sequence does not wait.
/// Called only in real shell mode (`run_shell`), never in `--overlay`.
pub(super) fn signal_winlogon_shell_ready() {
    use windows_sys::Win32::{
        Foundation::CloseHandle,
        System::Threading::{EVENT_MODIFY_STATE, OpenEventW, SetEvent},
    };
    let n = signal_events_with(&WINLOGON_SHELL_EVENTS, |name| unsafe {
        let h = OpenEventW(EVENT_MODIFY_STATE, 0, wide(name).as_ptr());
        if h.is_null() {
            return false;
        }
        let ok = SetEvent(h) != 0;
        CloseHandle(h);
        ok
    });
    log(&format!("winlogon shell events signalled: {n}/{}", WINLOGON_SHELL_EVENTS.len()));
}
