use super::*;

pub(super) fn lookup(hwnd: HWND, target: &Target<'_>) -> Lookup {
    let (entry, inserted, cached) = INDICES.with_borrow_mut(|m| {
        if let Some(&entry) = m.get(target.path) { return (entry, false, true); }
        if m.len() >= MAX_ENTRIES {
            // Workers still own Pending answers: dropping one strands its row without a repaint. Evict only completed
            // answers; if every slot is in flight, answer this one synchronously instead of overfilling the cache.
            m.retain(|_, entry| matches!(entry, Entry::Pending));
        }
        if m.len() >= MAX_ENTRIES { return (Entry::Pending, false, false); }
        m.insert(target.path.to_path_buf(), Entry::Pending);
        (Entry::Pending, true, true)
    });
    match entry {
        Entry::Ready(index) => Lookup::Ready(index),
        Entry::Pending if inserted => {
            let queued = crate::rowicons::request_overlay(
                hwnd, target.dir.to_path_buf(), target.i, target.name.to_string(), target.path.to_path_buf(), generation(),
            );
            if queued { return Lookup::Pending; }
            let index = query(target.path);
            store(target.path, index);
            Lookup::Ready(index)
        }
        Entry::Pending if !cached => Lookup::Ready(query(target.path)),
        Entry::Pending => Lookup::Pending,
    }
}

pub(super) unsafe fn load(icon_index: i32, px: i32) -> Option<(Box<[u32]>, *mut GpBitmap)> {
    let overlay = overlay_index(icon_index);
    if overlay == 0 { return None; }
    let index = base_index(icon_index);
    let preferred = if px <= 16 { SHIL_SMALL as i32 } else { desk_icons::choose_shil(px) };
    // A legacy icon can sit unscaled in the corner of its JUMBO slot. Detect that on the plain icon first and load
    // the overlay from the matching extra-large list instead of discarding or misplacing a 256px composite.
    let preferred = if preferred == SHIL_JUMBO as i32 {
        let plain = desk_icons::shil_icon(SHIL_JUMBO as i32, index);
        let corner = !plain.is_null() && desk_icons::hicon_pixels(plain).is_some_and(|(w, h, argb)| {
            desk_icons::is_jumbo_corner_icon(w, h, &argb, desk_icons::shil_px(SHIL_EXTRALARGE as i32))
        });
        if !plain.is_null() { DestroyIcon(plain); }
        if corner { SHIL_EXTRALARGE as i32 } else { preferred }
    } else {
        preferred
    };
    let mut hi = ptr::null_mut();
    for &shil in shell_sizes(preferred) {
        hi = desk_icons::shil_icon_overlay(shil, index, overlay);
        if !hi.is_null() { break; }
    }
    if hi.is_null() { return None; }
    let pixels = desk_icons::hicon_pixels(hi);
    DestroyIcon(hi);
    let (sw, sh, src) = pixels?;
    desk_icons::scale_to_px(sw, sh, src, px)
}

// Prefer the selected native list, then every smaller list before falling back to the small shell icon.
pub(super) fn shell_sizes(preferred: i32) -> &'static [i32] {
    match preferred {
        s if s == SHIL_JUMBO as i32 => &[SHIL_JUMBO as i32, SHIL_EXTRALARGE as i32, SHIL_LARGE as i32, SHIL_SMALL as i32],
        s if s == SHIL_EXTRALARGE as i32 => &[SHIL_EXTRALARGE as i32, SHIL_LARGE as i32, SHIL_SMALL as i32],
        s if s == SHIL_LARGE as i32 => &[SHIL_LARGE as i32, SHIL_SMALL as i32],
        _ => &[SHIL_SMALL as i32],
    }
}
