//! Decide whether a folder window would just relaunch with identical privileges.
use super::session::{donor_elevation, session_donors};
use windows_sys::Win32::{
    Foundation::CloseHandle,
    Security::{GetTokenInformation, TOKEN_QUERY, TokenElevationType, TokenElevationTypeDefault},
    System::{RemoteDesktop::ProcessIdToSessionId, Threading::{GetCurrentProcess, OpenProcessToken}},
};

/// Only for interactive administrators without a linked limited token. Never
/// treat a failed spawn, an unreadable shell token or a command-line flag as proof.
pub fn admin_only_desktop() -> bool {
    if !super::elevated() { return false; }
    let (mut session, mut kind, mut len) = (0u32, 0i32, 0u32);
    unsafe {
        if ProcessIdToSessionId(std::process::id(), &mut session) == 0 || session == 0 {
            return false;
        }
        let mut token = std::ptr::null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return false;
        }
        let read = GetTokenInformation(token, TokenElevationType, (&raw mut kind).cast(), size_of::<i32>() as u32, &mut len);
        CloseHandle(token);
        if read == 0 || kind != TokenElevationTypeDefault { return false; }
    }
    let donors = session_donors();
    admin_shell(donors.into_iter().map(donor_elevation), super::job::uac_disabled())
}

fn admin_shell(mut elevations: impl Iterator<Item = Option<bool>>, uac_off: bool) -> bool {
    match elevations.next() {
        // A replacement shell can run without either of the Windows shell hosts.
        None => uac_off,
        Some(Some(true)) => elevations.all(|e| e == Some(true)),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_normal_or_unknown_host_prevents_admin_fallback() {
        for uac_off in [false, true] {
            assert!(admin_shell([Some(true)].into_iter(), uac_off));
            assert!(!admin_shell([Some(true), Some(false)].into_iter(), uac_off));
            assert!(!admin_shell([Some(false), Some(true)].into_iter(), uac_off));
            assert!(!admin_shell([Some(true), None].into_iter(), uac_off));
            assert_eq!(admin_shell(std::iter::empty(), uac_off), uac_off);
        }
    }
}
