/// Drive roots, system and profile folders are never touched from here.
pub(crate) fn protected(p: &str) -> bool {
    let l = p.trim_end_matches('\\').to_lowercase();
    if !l.contains('\\') {
        return true; // "c:"
    }
    let var = |k: &str| std::env::var(k).ok().map(|v| v.trim_end_matches('\\').to_lowercase());
    let win = var("SystemRoot");
    if win.as_ref().is_some_and(|w| l == *w || l.starts_with(&format!("{w}\\"))) {
        return true;
    }
    let profile = var("USERPROFILE");
    let users = profile.as_ref().and_then(|p| p.rsplit_once('\\').map(|(d, _)| d.to_string()));
    // any user's profile, Public and Default included
    if users.as_ref().is_some_and(|u| l.rsplit_once('\\').is_some_and(|(d, _)| d == u.as_str())) {
        return true;
    }
    // the folders themselves, not what is in them
    const OWN: [&str; 13] = ["appdata", r"appdata\local", r"appdata\local\programs", r"appdata\locallow", r"appdata\roaming", "desktop", "documents", "downloads", "pictures", "music", "videos", "favorites", "onedrive"];
    let homes = [profile.clone(), var("OneDrive"), var("PUBLIC")];
    if homes.iter().flatten().any(|h| l.strip_prefix(h.as_str()).and_then(|r| r.strip_prefix('\\')).is_some_and(|r| OWN.contains(&r))) {
        return true;
    }
    if var("ProgramFiles").is_some_and(|p| l == format!("{p}\\windowsapps")) {
        return true;
    }
    ["ProgramFiles", "ProgramFiles(x86)", "ProgramData", "CommonProgramFiles", "CommonProgramFiles(x86)", "CommonProgramW6432", "OneDrive", "PUBLIC"].iter().filter_map(|k| var(k)).chain(profile).chain(users).any(|x| l == x)
}
