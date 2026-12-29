use super::*;

/// An unattended update must restart only the bar it actually replaced.
/// Smooth is first on x64, classic topbar can be active on either architecture.
/// A SYSTEM caller must use the matching logon task, never spawn the UI directly.
pub fn restart_stale_topbar(run_task: impl Fn(&str) -> bool) -> Option<bool> {
    let running = running_exe_snapshot();
    for path in component_exe_paths("topbar") {
        let Some(task) = bar_task(&path) else { continue };
        if !path.is_file() { continue; }
        let target = path.to_string_lossy().to_lowercase();
        let mtime = file_mtime_100ns(&path);
        let stale: Vec<u32> = running.iter()
            .filter(|(_, p, created)| is_running_stale(p, &target, *created, mtime))
            .map(|(pid, ..)| *pid)
            .collect();
        if stale.is_empty() { continue; }
        for pid in stale {
            crate::proc::kill(pid);
        }
        std::thread::sleep(std::time::Duration::from_millis(250));
        return Some(run_task(task));
    }
    None
}

fn bar_task(path: &std::path::Path) -> Option<&'static str> {
    match path.file_name()?.to_str()? {
        "smooth.exe" => Some("smooth"),
        "topbar.exe" => Some("topbar"),
        _ => None,
    }
}

#[test]
fn restarts_the_running_bar_only() {
    for (file, task) in [("smooth.exe", Some("smooth")), ("topbar.exe", Some("topbar")), ("reshell.exe", None)] {
        assert_eq!(bar_task(std::path::Path::new(file)), task);
    }
}
