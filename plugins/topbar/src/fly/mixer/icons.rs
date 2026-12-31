use super::*;

/// The icons of apps that are gone go too.
pub(super) fn drop_old_icons() {
    let used: HashSet<String> = MIXER_APPS.with_borrow(|apps| apps.iter().map(|a| a.exe.to_lowercase()).collect());
    MIXER_ICONS.with_borrow_mut(|m| m.retain(|exe, ic| {
        let keep = used.contains(exe);
        if !keep && !ic.is_null() { unsafe { DestroyIcon(*ic); } }
        keep
    }));
}

pub(super) fn absorb(mut snap: MixerSnapshot) {
    if let Some(list) = snap.devices.take() {
        devices::install(list);
        MIXER_READY.set(true);
        MIXER_SCROLL.set(clamp_scroll(MIXER_SCROLL.get(), current_metrics().max_scroll));
        return;
    }
    MIXER_ICONS.with_borrow_mut(|m| {
        for (exe, raw) in snap.new_icons.drain(..) {
            let ic = raw as HICON;
            if let Some(old) = m.insert(exe, ic) {
                if !old.is_null() && old != ic {
                    unsafe { DestroyIcon(old); }
                }
            }
        }
    });
    let dragged = MIXER_DRAG_ID.get();
    MIXER_APPS.with_borrow_mut(|cur| {
        let mut next = std::mem::take(&mut snap.apps);
        if let Some(id) = dragged {
            if let Some(prev) = cur.iter().find(|a| a.id == id) {
                if let Some(dst) = next.iter_mut().find(|a| a.id == id) {
                    dst.vol = prev.vol;
                    dst.muted = prev.muted;
                }
            }
        }
        *cur = next;
    });
    drop_old_icons();
    MIXER_READY.set(true);
    let m = current_metrics();
    MIXER_SCROLL.set(clamp_scroll(MIXER_SCROLL.get(), m.max_scroll));
}
