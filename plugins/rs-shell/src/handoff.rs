//! Winlogon reads the new Shell value at the next sign-in. Setup requests
//! the intermediate overlay for the already running session.
pub(crate) fn allow(safe: bool, direct_shell: bool, after_install: bool) -> bool {
    !safe && (!direct_shell || after_install)
}

#[cfg(test)]
mod tests {
    #[test]
    fn installing_a_direct_shell_still_needs_a_desktop_in_this_session() {
        assert!(super::allow(false, true, true));
        assert!(!super::allow(false, true, false)); // stale logon task
        assert!(super::allow(false, false, false));
        assert!(super::allow(false, false, true));
        for direct in [true, false] {
            for install in [true, false] {
                assert!(!super::allow(true, direct, install));
            }
        }
    }
}
