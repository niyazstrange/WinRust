use super::*;

pub(in super::super) fn match_shell_hook(table: &i18n::shortcuts::Table, cur: u32, vk: u32) -> Option<ShellHook> {
    [
        (Action::ShellOpenFiles, ShellHook::Files),
        (Action::ShellShowDesktop, ShellHook::Desktop),
        (Action::ShellOpenSettings, ShellHook::Settings),
        (Action::ShellOpenTerminal, ShellHook::Terminal),
    ]
    .into_iter()
    .find_map(|(act, hook)| table[act as usize].matches(cur, vk).then_some(hook))
}

/// Default Win+E belongs to WinRust only while its file manager replaces Explorer. Otherwise leave the key
/// to Windows or to another file manager's integration (e.g. Arke, #1070); a user's own remap is still ours.
pub(in super::super) fn owns_shell_hook(act: ShellHook, files_default: bool, has_file_manager: bool) -> bool {
    act != ShellHook::Files || !files_default || has_file_manager
}

pub(in super::super) fn match_window_mgmt_hook(table: &i18n::shortcuts::Table, cur: u32, vk: u32, explorer_up: bool) -> Option<(u32, usize, isize)> {
    use i18n::shortcuts::Action;
    for (act, msg, wp, lp) in [
        (Action::BarSnapLeft, WIN_ARROW, 0, 0),
        (Action::BarSnapRight, WIN_ARROW, 1, 0),
        (Action::BarSnapUp, WIN_ARROW, 2, 0),
        (Action::BarSnapDown, WIN_ARROW, 3, 0),
        (Action::BarMoveLeftMonitor, WIN_ARROW, 0, 1),
        (Action::BarMoveRightMonitor, WIN_ARROW, 1, 1),
        (Action::BarMinimizeAll, WIN_MIN, 0, 0),
        (Action::BarRestoreAll, WIN_MIN, 1, 0),
        (Action::BarMinimizeOthers, WIN_MIN, 2, 0),
    ] {
        let configured = table[act as usize];
        if (!explorer_up || configured != act.default()) && configured.matches(cur, vk) {
            return Some((msg, wp, lp));
        }
    }
    None
}

/// Default Win+Q closes the foreground window, but yields to any other global action the user explicitly bound
/// to that chord (e.g. `search.win_s = Win+Q`): the launcher skips Win global hotkeys while the bar runs, so
/// shadowing it here would silently retarget the user's configured search. An explicit close remap wins on its chord.
pub(in super::super) fn matches_close_foreground(table: &sc::Table, cur: u32, vk: u32) -> bool {
    let configured = table[Action::BarCloseWindow as usize];
    configured.matches(cur, vk)
        && (configured != Action::BarCloseWindow.default()
            || !sc::ALL.iter().any(|&a| a != Action::BarCloseWindow && a.global()
                && table[a as usize] != a.default() && table[a as usize].matches(cur, vk)))
}

/// `TaskmgrToggle` (default Ctrl+Alt+T) or the system `Ctrl+Shift+Esc` chord while `rtaskmgr-win32` is installed.
/// Default `TaskmgrToggle` yields to any other global action explicitly bound to the same chord, and `Ctrl+Shift+Esc`
/// yields to any global action bound to it (mirroring `ctrl_esc_start`).
pub(in super::super) fn matches_taskmgr_hook(table: &sc::Table, cur: u32, vk: u32, installed: bool) -> bool {
    if !installed {
        return false;
    }
    let configured = table[Action::TaskmgrToggle as usize];
    if configured.matches(cur, vk) {
        return configured != Action::TaskmgrToggle.default()
            || !sc::ALL.iter().any(|&a| {
                a != Action::TaskmgrToggle && a.global() && table[a as usize] != a.default() && table[a as usize].matches(cur, vk)
            });
    }
    cur == sc::MOD_CONTROL | sc::MOD_SHIFT
        && vk == VK_ESCAPE as u32
        && !sc::ALL.iter().any(|&a| a.global() && table[a as usize].matches(cur, vk))
}

pub(in super::super) fn matches_win_q_fallback(table: &i18n::shortcuts::Table, cur: u32, vk: u32) -> bool {
    use i18n::shortcuts::{self as sc, Action};
    vk == 0x51
        && cur == sc::MOD_WIN
        && table[Action::SearchWinS as usize] == Action::SearchWinS.default()
        && !sc::ALL.iter().any(|&a| a.global() && table[a as usize].matches(sc::MOD_WIN, 0x51))
}
