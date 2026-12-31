use super::*;

/// View Bar Spotify, its mod file and the `viewbar` command, all in the signed-in user's profile.
pub(super) fn widget_install(src: &Path) {
    let (Some(exe), Some(la), Some(ra)) = (vbs_exe(), user_local_appdata(), user_roaming_appdata()) else { return };
    let _ = run("taskkill", &["/f", "/im", "view-bar-spotify.exe"]);
    let placed = winrust_common::launch::as_user(|| {
        let _ = fs::create_dir_all(exe.parent().unwrap());
        let mods = ra.join(r"WinRust\mods");
        let _ = fs::create_dir_all(&mods);
        let _ = fs::write(mods.join("view-bar-spotify.txt"), include_str!("../../../mods/view-bar-spotify.txt"));
        let wa = la.join(r"Microsoft\WindowsApps");
        let _ = fs::create_dir_all(&wa);
        let _ = fs::write(wa.join("viewbar.cmd"), format!("@echo off\r\nrem View Bar Spotify\r\nset \"how=\"\r\nif /i \"%~1\"==\"off\" set \"how=--close\"\r\nstart \"\" \"{}\" %how%\r\n", exe.display()));
        put(src, &exe)
    });
    soft("view-bar-spotify", placed.unwrap_or(Ok(())));
    let _ = winrust_common::launch::program(&exe.to_string_lossy());
}
