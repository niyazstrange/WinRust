use super::*;

/// The recent files are shown at once; the ones that are gone leave the list when the disks have answered.
pub(crate) fn check_recent(h: HWND) {
    use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
    static BUSY: AtomicBool = AtomicBool::new(false);
    let paths = st(|s| if s.recent { s.results.clone() } else { vec![] });
    if paths.is_empty() || BUSY.swap(true, Relaxed) { return; }
    let hw = h as isize;
    if std::thread::Builder::new().spawn(move || {
        let gone = recent::gone(paths);
        BUSY.store(false, Relaxed);
        if gone.is_empty() { return; }
        *GONE.lock().unwrap() = gone;
        unsafe { PostMessageW(hw as HWND, WM_GONE, 0, 0); }
    }).is_err() { BUSY.store(false, Relaxed); }
}

pub(crate) unsafe fn drop_gone(h: HWND) {
    let gone = std::mem::take(&mut *GONE.lock().unwrap());
    let changed = st(|s| {
        // not under an open menu or a name box: they belong to a row
        if !s.recent || s.menu.is_some() || s.rename.is_some() || s.purge.is_some() { return false; }
        s.sel = recent::drop_gone(&mut s.results, s.sel, &gone);
        s.top = s.top.min(s.results.len().saturating_sub(MAX_ROWS)).min(s.sel);
        s.recent = !s.results.is_empty();
        s.th = target_height(s);
        true
    });
    if changed { start_anim(h); }
}
