use super::*;

/// Runs a `RecoverRelease` on `kb-synth`: skips `SendInput` if the key already cleared or was re-pressed, or if
/// the foreground window blocks `SendInput` / is a remote desktop, and trips `SENDINPUT_BLOCKED` after consecutive
/// silent drops so UIPI/anti-cheat filters never cause a swallow loop.
pub(in crate::run) unsafe fn exec_recover_release(vk: u16, ext: bool) -> bool {
    let async_down = GetAsyncKeyState(vk as i32) < 0;
    let tracked_down = modifier_tracked_down(vk);
    let ctrl_down = GetAsyncKeyState(VK_CONTROL as i32) < 0;
    let still_down = should_release_stuck_alt(vk, async_down, tracked_down, ctrl_down);
    if !still_down {
        STUCK_DROP_STREAK.store(0, Relaxed);
        return true;
    }
    let blocked = SENDINPUT_BLOCKED.load(Relaxed);
    let remote = REMOTE_FG.load(Relaxed);
    let fg_blocked = if !blocked && !remote {
        let fg = GetForegroundWindow();
        let mut pid = 0u32;
        if !fg.is_null() { GetWindowThreadProcessId(fg, &mut pid); }
        let b = fg_blocks_synth(pid);
        if b { SENDINPUT_BLOCKED.store(true, Relaxed); }
        b
    } else {
        false
    };
    if !should_run_recover_release(vk, async_down, tracked_down, ctrl_down, blocked, remote, fg_blocked) {
        return false;
    }
    if !masked_release(vk, ext) {
        SENDINPUT_BLOCKED.store(true, Relaxed);
        if matches!(vk, VK_LWIN | VK_RWIN) { note_suppress(false); }
        return false;
    }
    let still_stuck = should_release_stuck_alt(
        vk,
        GetAsyncKeyState(vk as i32) < 0,
        modifier_tracked_down(vk),
        GetAsyncKeyState(VK_CONTROL as i32) < 0,
    );
    let (next_streak, blocked) = drop_streak_blocks(still_stuck, STUCK_DROP_STREAK.load(Relaxed));
    STUCK_DROP_STREAK.store(next_streak, Relaxed);
    if blocked {
        SENDINPUT_BLOCKED.store(true, Relaxed);
    } else if !still_stuck {
        SENDINPUT_BLOCKED.store(false, Relaxed);
    }
    !blocked
}
