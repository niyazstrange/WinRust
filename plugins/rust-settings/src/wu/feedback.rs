use super::*;

/// Shows an update's licence terms; they are accepted only by the user's "Yes".
pub(super) fn agrees(title: &str, terms: &str) -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{IDYES, MB_DEFBUTTON2, MB_SETFOREGROUND, MB_TOPMOST, MB_YESNO, MessageBoxW};
    // shortcut: a message box cannot scroll, long terms are cut; a scrolling dialog if real updates need it
    let cut: String = terms.chars().take(2000).collect();
    let text = trf!("rust_settings.accept_the_licence_terms_and_install", cut = cut);
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let flags = MB_YESNO | MB_DEFBUTTON2 | MB_SETFOREGROUND | MB_TOPMOST;
    unsafe { MessageBoxW(std::ptr::null_mut(), wide(&text).as_ptr(), wide(title).as_ptr(), flags) == IDYES }
}

pub(super) fn succeeded(c: OperationResultCode) -> bool {
    c == orcSucceeded || c == orcSucceededWithErrors
}

/// The last install in one line.
pub(super) fn summary(results: &[(Found, Outcome)]) -> String {
    if results.is_empty() {
        return tr!("rust_settings.nothing_to_install").into();
    }
    let failed = results.iter().filter(|(_, o)| !o.installed()).count();
    if failed > 0 {
        return trf!("rust_settings.of_updates_were_not_installed", failed, results.len());
    }
    if results.iter().any(|(_, o)| *o == Outcome::Restart) { tr!("rust_settings.installed_restart_to_finish").into() } else { tr!("rust_settings.updates_installed").into() }
}
