use super::*;

/// Dismisses an open flyout when foreground moves to another process (covers flyouts that never became active).
pub(crate) unsafe fn on_external_foreground() {
    if PREVIEW.load(Relaxed) || RECLAIM_TRIES.get() > 0 {
        return;
    }
    let hw = FH.get();
    let Some(k) = FLY.get() else { return };
    if hw.is_null() || GetForegroundWindow() == hw {
        return;
    }
    if !defer_close_for_drag(hw, k) && !own_click::holds(hw) {
        close();
    }
}
