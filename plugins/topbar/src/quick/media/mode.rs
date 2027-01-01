use super::*;

pub(super) fn read_media_mode(force: bool) {
    use std::sync::atomic::Ordering::Relaxed;
    let (mgr_ok, m) = scan_direct();
    if let Some((_, _, s)) = &m
        && winrust_common::style::caelestia()
        && let Ok(props) = s.TryGetMediaPropertiesAsync().and_then(|a| a.join())
    {
        art::keep(&props);
    }
    if let Some((props, mut media, s)) = m {
        BRIDGE_ACTIVE.store(false, Relaxed);
        let old = {
            let mut media_guard = MEDIA.lock().unwrap();
            let mut session_guard = SESSION.lock().unwrap();
            let prev = media_guard.as_ref().filter(|_| session_guard.as_ref() == Some(&s));
            (media.title, media.artist) = props_or_keep(props, prev);
            *media_guard = Some(media);
            session_guard.replace(s)
        };
        drop(old);
        return;
    }
    let elevated = winrust_common::launch::elevated();
    let has_donor = elevated && winrust_common::launch::has_session_user_token();
    let now = wall_ms();
    let elapsed = now.saturating_sub(LAST_BRIDGE_MS.load(Relaxed));
    let active = BRIDGE_ACTIVE.load(Relaxed);
    let audio = has_donor && !force && !active && elapsed >= 2000 && !super::super::source::sounding_apps().0.is_empty();
    if bridge::should_query(elevated, has_donor, force, active, !mgr_ok, audio, elapsed) {
        LAST_BRIDGE_MS.store(now, Relaxed);
        let bridged = bridge::query_media().flatten();
        BRIDGE_ACTIVE.store(bridged.is_some(), Relaxed);
        let old = {
            *MEDIA.lock().unwrap() = bridged;
            SESSION.lock().unwrap().take()
        };
        drop(old);
        return;
    }
    if !active {
        let old = {
            *MEDIA.lock().unwrap() = None;
            SESSION.lock().unwrap().take()
        };
        drop(old);
    }
}
