use super::*;

/// Trusted Windows paths for a redirected executable, in resolution order for bare names.
pub(super) fn trusted_candidates(exe: &str, dirs: &TrustedDirs) -> Vec<String> {
    let mut out = Vec::new();
    let push = |out: &mut Vec<String>, dir: &str, name: &str| {
        let dir = dir.trim_end_matches(['\\', '/']);
        if !dir.is_empty() {
            out.push(format!(r"{dir}\{name}"));
        }
    };
    match exe {
        "notepad.exe" => {
            push(&mut out, &dirs.system32, "notepad.exe");
            push(&mut out, &dirs.windows, "notepad.exe");
            if let Some(wow) = &dirs.syswow64 { push(&mut out, wow, "notepad.exe"); }
        }
        "calc.exe" => {
            push(&mut out, &dirs.system32, "calc.exe");
            if let Some(wow) = &dirs.syswow64 { push(&mut out, wow, "calc.exe"); }
        }
        "regedit.exe" => {
            push(&mut out, &dirs.windows, "regedit.exe");
            if let Some(wow) = &dirs.syswow64 { push(&mut out, wow, "regedit.exe"); }
            push(&mut out, &dirs.system32, "regedit.exe");
        }
        "mmc.exe" => {
            push(&mut out, &dirs.system32, "mmc.exe");
            if let Some(wow) = &dirs.syswow64 { push(&mut out, wow, "mmc.exe"); }
        }
        "wmplayer.exe" => {
            let pf = dirs.program_files.trim_end_matches(['\\', '/']);
            if !pf.is_empty() {
                out.push(format!(r"{pf}\Windows Media Player\wmplayer.exe"));
            }
            if let Some(pf86) = dirs.program_files_x86.as_deref().map(|d| d.trim_end_matches(['\\', '/'])).filter(|d| !d.is_empty()) {
                out.push(format!(r"{pf86}\Windows Media Player\wmplayer.exe"));
            }
        }
        _ => {}
    }
    out
}
