use super::*;

pub(crate) unsafe fn restore_card(w: HWND) {
    const RESTORE_TO_MAX: u32 = 0x0002;
    let mut wp: WINDOWPLACEMENT = zeroed(); wp.length = size_of::<WINDOWPLACEMENT>() as u32;
    let placed = GetWindowPlacement(w, &mut wp) != 0;
    let remembered = take_maximized(w);
    // A WPF window parked off-screen without WS_MINIMIZE needs placement back on a monitor (#4134); ordinary
    // minimized windows keep the old async ShowWindowAsync path so "Restore all" does not stall on them.
    let parked_card = placed && IsIconic(w) == 0 && parked(w);
    let was_max = if parked_card { parked_was_max(remembered, wp.flags, wp.showCmd, placed) } else { remembered || (placed && wp.flags & RESTORE_TO_MAX != 0) };
    if parked_card {
        if MonitorFromRect(&wp.rcNormalPosition, MONITOR_DEFAULTTONULL).is_null() { clamp_placement(&mut wp.rcNormalPosition); }
        wp.showCmd = if was_max { 3 } else { 1 }; // SW_SHOWMAXIMIZED / SW_SHOWNORMAL
        wp.flags |= 4; // WPF_ASYNCWINDOWPLACEMENT: a busy app must not stall the bar
        // SetWindowPlacement can succeed while WPF stays parked (#4134).
        if SetWindowPlacement(w, &wp) == 0 { ShowWindowAsync(w, card_fallback_cmd(was_max)); } else { unpark_later(w, was_max); }
    } else {
        ShowWindowAsync(w, card_fallback_cmd(was_max));
    }
}
