//! Detached Taskbar Guard watchdog and `--try` / `--restore` CLI dispatch.
//! Clean-room MIT / Apache-2.0 reimplementation for WinRust, inspired by the
//! detached watchdog and trial-mode safety model in `fursonek/smooth`.
//!
//! Launch chain: the bar spawns `--guard <pid> [restarts]`, which immediately
//! spawns `--watch <pid> [restarts]` in a detached process group and exits.
//! Because the trampoline exits right away, Task Manager's "End process tree"
//! on the bar cannot terminate the watcher. The watcher trims its working set
//! and blocks on `WaitForSingleObject` with zero polling.

use super::*;
use std::time::{Duration, Instant};
use windows_sys::Win32::System::{
    Memory::SetProcessWorkingSetSizeEx,
    Threading::{
        CreateMutexW, GetCurrentProcess, GetExitCodeProcess, INFINITE, OpenMutexW,
        PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE, WaitForSingleObject,
    },
};

const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
const DETACHED_PROCESS: u32 = 0x0000_0008;
const SYNCHRONIZE: u32 = 0x0010_0000;
const PANIC_UNWIND_CODE: u32 = 101;
const MIN_UPTIME_SECS: u64 = 60;
const STABLE_RESET_SECS: u64 = 600;
const MAX_RESTARTS: u32 = 3;
const SETTLE_WAIT_SECS: u64 = 2;
const SETTLE_MAX_STEPS: u32 = 60;
pub(crate) const RESTARTS_ENV: &str = "TOPBAR_GUARD_RESTARTS";
pub(crate) const SINGLE_MUTEX: &str = "Local\\topbar-single";
pub(crate) const TRY_MUTEX: &str = "Local\\topbar-try";
pub(crate) const GUARD_MUTEX: &str = "Local\\topbar-guard";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CliMode {
    Try,
    Restore,
    Detach { pid: u32, restarts: u32 },
    Watch { pid: u32, restarts: u32 },
}

/// Parses guard and safety CLI flags. Returns `None` for normal startup and
/// unrelated helper flags (`--hook`, `--shot`, `--clip`, `--preview`, etc.).
pub(crate) fn parse_cli_mode(argv: &[String]) -> Option<CliMode> {
    let flag = argv.get(1).map(String::as_str)?;
    match flag {
        "--try" => Some(CliMode::Try),
        "--restore" => Some(CliMode::Restore),
        "--guard" => {
            let pid = parse_u32(argv.get(2))?;
            let restarts = parse_u32(argv.get(3)).unwrap_or(0);
            Some(CliMode::Detach { pid, restarts })
        }
        "--watch" => {
            let pid = parse_u32(argv.get(2))?;
            let restarts = parse_u32(argv.get(3)).unwrap_or(0);
            Some(CliMode::Watch { pid, restarts })
        }
        _ => None,
    }
}

fn parse_u32(arg: Option<&String>) -> Option<u32> {
    arg.and_then(|s| s.parse::<u32>().ok())
}

pub(crate) fn single_instance_mutex(trial: bool) -> &'static str {
    if trial { TRY_MUTEX } else { SINGLE_MUTEX }
}

/// WinRust uses `panic = "abort"` (NTSTATUS codes like `0xC0000409`); unwind
/// panics exit with code `101`. Deliberate kills (`0`, `1`, `u32::MAX`) are not crashes.
pub(crate) fn is_crash_exit(code: u32) -> bool {
    code == PANIC_UNWIND_CODE || (code >= 0x8000_0000 && code != u32::MAX)
}

/// Decides whether the guard should relaunch the bar after it exited with `code`
/// after running `lived_secs` seconds. Returns the next restart count, or `None`
/// to keep the bar closed with the Windows taskbar restored.
pub(crate) fn next_restart_count(code: u32, lived_secs: u64, prev_restarts: u32) -> Option<u32> {
    if !is_crash_exit(code) || lived_secs < MIN_UPTIME_SECS {
        return None;
    }
    if lived_secs >= STABLE_RESET_SECS {
        return Some(0);
    }
    (prev_restarts < MAX_RESTARTS).then_some(prev_restarts + 1)
}

/// Computes the bar rectangle in `--try` mode so it sits inside the existing
/// work area right beside (above/below) the visible Windows taskbar.
pub(crate) fn try_bar_rect(work: [i32; 4], bar_h: i32, at_top: bool) -> (i32, i32, i32, i32) {
    let [l, t, r, b] = work;
    let h = bar_h.max(1).min((b - t).max(1));
    let y = if at_top { t } else { b - h };
    (l, y, (r - l).max(1), h)
}

/// Whether the post-restore settle loop should keep waiting for Explorer's taskbar.
pub(crate) fn should_settle_retry(tray_present: bool, tray_visible: bool, bar_up: bool) -> bool {
    !bar_up && (!tray_present || !tray_visible)
}

pub(crate) fn current_restarts() -> u32 {
    std::env::var(RESTARTS_ENV).ok().and_then(|s| s.parse().ok()).unwrap_or(0)
}

fn spawn_detached(args: &[&str], restarts_env: Option<u32>) {
    if let Ok(exe) = std::env::current_exe() {
        let mut cmd = Command::new(exe);
        cmd.args(args).creation_flags(CREATE_NEW_PROCESS_GROUP | DETACHED_PROCESS | NO_WINDOW);
        if let Some(n) = restarts_env {
            cmd.env(RESTARTS_ENV, n.to_string());
        }
        let _ = cmd.spawn();
    }
}

/// Starts the trampoline guard process for the current bar PID.
pub(crate) fn start() {
    if is_try() {
        return;
    }
    let pid = std::process::id().to_string();
    let restarts = current_restarts().to_string();
    spawn_detached(&["--guard", &pid, &restarts], None);
}

fn mutex_exists(name: &str) -> bool {
    unsafe {
        let h = OpenMutexW(SYNCHRONIZE, 0, wide(name).as_ptr());
        if !h.is_null() {
            CloseHandle(h);
            true
        } else {
            GetLastError() == ERROR_ACCESS_DENIED
        }
    }
}

pub(crate) fn bar_running() -> bool {
    mutex_exists(SINGLE_MUTEX)
}

fn acquire_guard_mutex() -> Option<HANDLE> {
    unsafe {
        let h = CreateMutexW(null(), 0, wide(GUARD_MUTEX).as_ptr());
        if h.is_null() {
            return None;
        }
        if GetLastError() == ERROR_ALREADY_EXISTS {
            CloseHandle(h);
            return None;
        }
        Some(h)
    }
}

fn wait_for_target(pid: u32) -> Option<(u32, u64)> {
    unsafe {
        let proc_h = OpenProcess(PROCESS_SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if proc_h.is_null() {
            return None;
        }
        let _ = SetProcessWorkingSetSizeEx(GetCurrentProcess(), usize::MAX, usize::MAX, 0);
        let started = Instant::now();
        WaitForSingleObject(proc_h, INFINITE);
        let mut code = 0u32;
        let ok = GetExitCodeProcess(proc_h, &mut code) != 0;
        CloseHandle(proc_h);
        ok.then_some((code, started.elapsed().as_secs()))
    }
}

unsafe fn restore_all() {
    let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    touchpad::give_back();
    system_theme::restore();
    barmon::apply();
    restore_taskbar();
    announce();
}

unsafe fn settle_and_maybe_restart(exit: Option<(u32, u64)>, prev_restarts: u32) {
    if !bar_running() {
        restore_all();
    }
    thread::sleep(Duration::from_secs(SETTLE_WAIT_SECS));
    if !bar_running() {
        restore_taskbar();
    }
    if let Some((code, lived)) = exit {
        if let Some(next) = next_restart_count(code, lived, prev_restarts) {
            spawn_detached(&[], Some(next));
            return;
        }
    }
    for _ in 0..SETTLE_MAX_STEPS {
        let tb = tray()[0];
        let present = !tb.is_null();
        let visible = present && IsWindowVisible(tb) != 0;
        if !should_settle_retry(present, visible, bar_running()) {
            break;
        }
        restore_taskbar();
        thread::sleep(Duration::from_secs(1));
    }
}

const PROCESS_TERMINATE: u32 = 0x0001;

pub(crate) fn should_terminate_peer(pid: u32, own_pid: u32, own_path: Option<&str>, peer_path: Option<&str>, own_name: &str, peer_name: &str) -> bool {
    if pid == 0 || pid == own_pid { return false; }
    match (own_path, peer_path) {
        (Some(a), Some(b)) => a.eq_ignore_ascii_case(b),
        _ => !own_name.is_empty() && peer_name.eq_ignore_ascii_case(own_name),
    }
}

pub(crate) fn is_guard_cmdline(cmdline: &str) -> bool {
    cmdline.split_whitespace().any(|a| a == "--watch" || a == "--guard")
}

/// Stops any other running instance of this exe (watchers first, then the bar)
/// and waits briefly for exit so it cannot immediately re-hide the taskbar.
fn terminate_running_instances() {
    let own_pid = std::process::id();
    let own_exe = std::env::current_exe().ok();
    let own_path = own_exe.as_ref().map(|p| p.to_string_lossy().into_owned());
    let own_name = own_exe.as_ref().and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned())).unwrap_or_else(|| "topbar.exe".into());
    let (mut guards, mut bars) = (Vec::new(), Vec::new());
    for (pid, name) in winrust_common::proc::list() {
        let peer_path = name.eq_ignore_ascii_case(&own_name).then(|| winrust_common::proc::exe_path(pid)).flatten();
        if should_terminate_peer(pid, own_pid, own_path.as_deref(), peer_path.as_deref(), &own_name, &name) {
            if winrust_common::proc::cmdline(pid).is_some_and(|c| is_guard_cmdline(&c)) { guards.push(pid); } else { bars.push(pid); }
        }
    }
    let stop = |pids: &[u32]| unsafe {
        let mut hs = Vec::new();
        for &pid in pids {
            let h = OpenProcess(PROCESS_TERMINATE | PROCESS_SYNCHRONIZE, 0, pid);
            if !h.is_null() { TerminateProcess(h, 1); hs.push(h); }
        }
        for h in hs { WaitForSingleObject(h, 1500); CloseHandle(h); }
    };
    stop(&guards);
    stop(&bars);
}

/// Dispatches `--try`, `--restore`, `--guard`, and `--watch`; returns `true` to exit immediately.
pub(crate) unsafe fn handle_cli(argv: &[String]) -> bool {
    let Some(mode) = parse_cli_mode(argv) else { return false };
    match mode {
        CliMode::Try => { TRY_MODE.store(true, Relaxed); false }
        CliMode::Restore => {
            startup::init_dpi_awareness();
            terminate_running_instances();
            restore_all();
            true
        }
        CliMode::Detach { pid, restarts } => {
            spawn_detached(&["--watch", &pid.to_string(), &restarts.to_string()], None);
            true
        }
        CliMode::Watch { pid, restarts } => {
            let Some(guard_lock) = acquire_guard_mutex() else { return true };
            startup::init_dpi_awareness();
            let exit = wait_for_target(pid);
            settle_and_maybe_restart(exit, restarts);
            CloseHandle(guard_lock);
            true
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(xs: &[&str]) -> Vec<String> {
        xs.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn cli_mode_parses_guard_try_and_restore() {
        assert_eq!(parse_cli_mode(&args(&["topbar.exe"])), None);
        assert_eq!(parse_cli_mode(&args(&["topbar.exe", "--hook"])), None);
        assert_eq!(parse_cli_mode(&args(&["topbar.exe", "--try"])), Some(CliMode::Try));
        assert_eq!(parse_cli_mode(&args(&["topbar.exe", "--restore"])), Some(CliMode::Restore));
        assert_eq!(parse_cli_mode(&args(&["topbar.exe", "--guard", "1234"])), Some(CliMode::Detach { pid: 1234, restarts: 0 }));
        assert_eq!(parse_cli_mode(&args(&["topbar.exe", "--watch", "42", "2"])), Some(CliMode::Watch { pid: 42, restarts: 2 }));
        assert_eq!(parse_cli_mode(&args(&["topbar.exe", "--guard", "bad"])), None);
    }

    #[test]
    fn crash_exit_classification_matches_winrust_and_unwind() {
        assert!(is_crash_exit(0xC000_0409)); // abort panic
        assert!(is_crash_exit(0xC000_0005)); // access violation
        assert!(is_crash_exit(0xE06D_7363)); // unhandled C++ exception
        assert!(is_crash_exit(PANIC_UNWIND_CODE));
        assert!(!is_crash_exit(0));
        assert!(!is_crash_exit(1)); // taskkill / Task Manager
        assert!(!is_crash_exit(u32::MAX)); // Stop-Process
    }

    #[test]
    fn restart_policy_prevents_loops_and_resets_after_stability() {
        assert_eq!(next_restart_count(0, 120, 0), None);
        assert_eq!(next_restart_count(1, 120, 0), None);
        assert_eq!(next_restart_count(0xC000_0409, 10, 0), None);
        assert_eq!(next_restart_count(0xC000_0409, 60, 0), Some(1));
        assert_eq!(next_restart_count(0xC000_0409, 120, 2), Some(3));
        assert_eq!(next_restart_count(0xC000_0409, 120, 3), None);
        assert_eq!(next_restart_count(0xC000_0409, STABLE_RESET_SECS, 3), Some(0));
    }

    #[test]
    fn try_bar_rect_stays_inside_work_area() {
        assert_eq!(try_bar_rect([0, 0, 1920, 1032], 48, false), (0, 984, 1920, 48));
        assert_eq!(try_bar_rect([0, 40, 1920, 1080], 48, true), (0, 40, 1920, 48));
        assert_eq!(try_bar_rect([100, 100, 500, 120], 48, false), (100, 100, 400, 20));
    }

    #[test]
    fn settle_retries_only_when_taskbar_missing_or_hidden_and_bar_down() {
        assert!(should_settle_retry(false, false, false));
        assert!(should_settle_retry(true, false, false));
        assert!(!should_settle_retry(true, true, false));
        assert!(!should_settle_retry(true, false, true));
    }

    #[test]
    fn single_instance_mutex_separates_try_mode() {
        assert_eq!(single_instance_mutex(false), SINGLE_MUTEX);
        assert_eq!(single_instance_mutex(true), TRY_MUTEX);
        assert_ne!(SINGLE_MUTEX, TRY_MUTEX);
    }

    #[test]
    fn restore_peer_matching_skips_self_and_detects_guards() {
        assert!(!should_terminate_peer(10, 10, Some(r"C:\topbar.exe"), Some(r"C:\topbar.exe"), "topbar.exe", "topbar.exe"));
        assert!(!should_terminate_peer(0, 10, Some(r"C:\topbar.exe"), Some(r"C:\topbar.exe"), "topbar.exe", "topbar.exe"));
        assert!(should_terminate_peer(20, 10, Some(r"C:\WinRust\topbar.exe"), Some(r"c:\winrust\topbar.exe"), "topbar.exe", "topbar.exe"));
        assert!(!should_terminate_peer(20, 10, Some(r"C:\WinRust\topbar.exe"), Some(r"C:\Other\topbar.exe"), "topbar.exe", "topbar.exe"));
        assert!(should_terminate_peer(20, 10, Some(r"C:\WinRust\topbar.exe"), None, "topbar.exe", "TOPBAR.EXE"));
        assert!(!should_terminate_peer(20, 10, Some(r"C:\WinRust\topbar.exe"), None, "topbar.exe", "explorer.exe"));
        assert!(is_guard_cmdline(r"C:\topbar.exe --watch 123 0"));
        assert!(is_guard_cmdline(r"C:\topbar.exe --guard 123 0"));
        assert!(!is_guard_cmdline(r"C:\topbar.exe"));
        assert!(!is_guard_cmdline(r"C:\topbar.exe --restore"));
    }
}
