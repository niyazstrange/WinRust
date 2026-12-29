use super::*;

pub fn valid_sid(s: &str) -> bool {
    s.strip_prefix("S-1-").is_some_and(|rest| {
        rest.split('-').all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
    })
}

/// A reg.exe key argument aimed at the user `sid`: `HKCU\x` becomes `HKU\<sid>\x`. Anything else (HKLM, values, flags) is unchanged.
pub fn for_user(arg: &str, sid: &str) -> String {
    let rest = ["HKCU", "HKEY_CURRENT_USER"].iter().find_map(|p| {
        (arg.len() >= p.len() && arg.is_char_boundary(p.len()) && arg[..p.len()].eq_ignore_ascii_case(p))
            .then(|| &arg[p.len()..])
            .filter(|r| r.is_empty() || r.starts_with('\\'))
    });
    rest.map_or_else(|| arg.to_string(), |r| format!("HKU\\{sid}{r}"))
}

/// `for_user` for the SID the installer passed in the environment; the arguments as they are when it passed none.
pub fn user_args(args: &[&str]) -> Vec<String> {
    let sid = std::env::var(SID_ENV).ok().filter(|s| valid_sid(s));
    args.iter().map(|a| sid.as_deref().map_or_else(|| a.to_string(), |s| for_user(a, s))).collect()
}
