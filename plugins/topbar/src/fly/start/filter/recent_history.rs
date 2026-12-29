use super::*;

pub(in crate::fly) fn clear_windows_recent() {
    WINDOWS_RECENT.with_borrow_mut(Vec::clear);
}

fn note_windows_recent(path: &str) {
    if crate::start_mac() || crate::start_recent_layout() == crate::StartRecentLayout::Off {
        return;
    }
    WINDOWS_RECENT.with_borrow_mut(|recent| push_windows_recent(recent, path));
}

pub(in super::super) fn push_windows_recent(recent: &mut Vec<String>, path: &str) {
    let path = path.to_lowercase();
    recent.retain(|p| *p != path);
    recent.insert(0, path);
    recent.truncate(32); // keep alternatives if some are already pinned or no longer in the app list
}

/// Do not remember document/folder shortcuts when the optional unfiltered Start list is enabled.
pub(in crate::fly) unsafe fn note_windows_recent_launch(app: &AppEntry) {
    if crate::start_mac() || crate::start_recent_layout() == crate::StartRecentLayout::Off || app.loose || !windows_recent_candidate(app) {
        return;
    }
    if !app.is_store && app.path_str.to_ascii_lowercase().ends_with(".lnk") {
        let target = crate::lnk_target(&app.path);
        if !target.ends_with(".exe") {
            return;
        }
    }
    note_windows_recent(&app.path_str);
}

fn windows_recent_candidate(app: &AppEntry) -> bool {
    let p = app.path_str.to_ascii_lowercase();
    !app.is_group && (app.is_store || p.ends_with(".exe") || p.ends_with(".lnk") || p.ends_with(".appref-ms") || p.ends_with(".url"))
}

pub(in super::super) fn select_windows_recent(history: &[String], eligible: impl Fn(&str) -> Option<usize>) -> Vec<usize> {
    history.iter().filter_map(|path| eligible(path)).take(WINDOWS_RECENT_MAX).collect()
}

/// Prepend Recent to the visible list while keeping All complete, so all row actions share the same indices.
pub(super) fn windows_recent(all: Vec<usize>) -> (Vec<usize>, Seg) {
    if crate::start_recent_layout() == crate::StartRecentLayout::Off || !QUERY.with_borrow(|q| q.is_empty()) {
        return (all, Seg { at: 0, n: 0, new: 0 });
    }
    if WINDOWS_RECENT.with_borrow(Vec::is_empty) {
        return (all, Seg { at: 0, n: 0, new: 0 });
    }
    let pinned_key = |p: &str| {
        if let Some(name) = crate::fly::resolve_uwp_pin_name(p) {
            name.to_lowercase()
        } else {
            std::path::Path::new(p).file_stem().unwrap_or_default().to_string_lossy().to_lowercase()
        }
    };
    let pins = if crate::opt(crate::Opt::NoStartPins) == 0 {
        lock_pins().all_paths().into_iter().map(|p| (p.to_lowercase(), pinned_key(p))).collect::<Vec<_>>()
    } else {
        Vec::new()
    };
    let apps = lock_apps();
    let mut head = WINDOWS_RECENT.with_borrow(|history| select_windows_recent(history, |path| {
        apps.iter().position(|app| {
            !app.loose && app.path_is(path)
                && windows_recent_candidate(app)
                && !pins.iter().any(|(p, n)| p == path || n == &app.lower)
        })
    }));
    let seg = Seg { at: 0, n: head.len(), new: 0 };
    head.extend(all);
    (head, seg)
}
