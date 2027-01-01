use super::*;

/// A fullscreen game, video or presentation, as Windows itself reports it (QUNS_BUSY / D3D fullscreen / presentation).
/// Not the bar's own rule: a maximized app must never hide the island.
/// Asked at most twice a second (it is not free, and every animation frame wants it).
pub(super) unsafe fn fullscreen_app() -> bool {
    // the bar's own look at the window in front comes first: Windows' answer below needs Explorer's taskbar, which is
    // not there under WinRust (it then says nothing at all, and the island stood over videos and games)
    if FULLSCREEN.load(Relaxed) {
        return true;
    }
    thread_local! { static FS: Cell<(u64, bool)> = const { Cell::new((0, false)) }; }
    let (at, v) = FS.get();
    if now().saturating_sub(at) < 500 {
        return v;
    }
    let v = crate::quns_fullscreen();
    FS.set((now(), v));
    v
}

/// Who has the screen now. `everywhere`: the island was asked to stay over games and videos too (IslandFullscreen).
/// `exclusive` only tells a fullscreen app that owns the screen from one that does not: by itself it hides nothing.
pub(in super::super) fn screen_of(everywhere: bool, full: bool, exclusive: bool) -> Screen {
    if everywhere || !full {
        Screen::Free
    } else if exclusive {
        Screen::Exclusive
    } else {
        Screen::Full
    }
}

/// Asked at most twice a second, like `fullscreen_app`.
pub(super) unsafe fn exclusive_app() -> bool {
    thread_local! { static EX: Cell<(u64, bool)> = const { Cell::new((0, false)) }; }
    let (at, v) = EX.get();
    if at != 0 && now().saturating_sub(at) < 500 {
        return v;
    }
    let v = crate::exclusive_fullscreen();
    EX.set((now(), v));
    v
}
