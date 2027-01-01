use super::*;

/// The same, with the caller's way to a path's target: finding it reads the shortcut, so a loop remembers it.
pub(in super::super) fn same_start_app_by(a: &str, b: &str, target: &mut dyn FnMut(&str) -> String) -> bool {
    let (a, b) = (a.trim(), b.trim());
    if a.is_empty() || b.is_empty() {
        return false;
    }
    if a.eq_ignore_ascii_case(b) {
        return true;
    }
    let (ta, tb) = (target(a), target(b));
    if !ta.is_empty() && ta.eq_ignore_ascii_case(&tb) {
        return true;
    }
    match (pin_exe_name(&ta), pin_exe_name(&tb)) {
        (Some(fa), Some(fb)) if fa == fb => {
            let (na, nb) = (pin_name_key(a), pin_name_key(b));
            !na.is_empty() && na == nb
        }
        _ => false,
    }
}
