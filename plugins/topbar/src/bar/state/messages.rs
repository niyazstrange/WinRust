use super::*;

/// Registers shell and Settings IPC messages on the main bar window and allows them through UIPI.
pub(crate) unsafe fn register_bar_msgs(hwnd: HWND) {
    TB_MSG.set(RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()));
    OPEN_BAR_SETTINGS_MSG.set(RegisterWindowMessageW(wide("WinRustOpenBarSettings").as_ptr()));
    RELOAD_OPTS_MSG.set(RegisterWindowMessageW(wide("WinRustReloadBarOpts").as_ptr()));
    ChangeWindowMessageFilterEx(hwnd, TB_MSG.get(), MSGFLT_ALLOW, null_mut());
    ChangeWindowMessageFilterEx(hwnd, OPEN_BAR_SETTINGS_MSG.get(), MSGFLT_ALLOW, null_mut());
    ChangeWindowMessageFilterEx(hwnd, RELOAD_OPTS_MSG.get(), MSGFLT_ALLOW, null_mut());
}
