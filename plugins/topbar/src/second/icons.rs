use super::*;

/// The icon of a button at this monitor's own pixel size (`fallback`, the one the shared caches hold, when the scale is the
/// main bar's anyway or the shell has none): pins by their shortcut, running apps the way the main bar finds theirs.
pub(in super::super) unsafe fn crisp_icon(b: &Btn, fallback: HICON) -> HICON {
    let scale = SCALE.get();
    // an Oxid dock may have its own icon size: its icons are kept by their size in pixels (negative, apart from the scales)
    let px = if crate::mac_dock() { -crate::mac::icon_load_px() } else { 0 };
    let main_px = if px == 0 {
        0
    } else {
        SCALE.set(BASE.get());
        let main = i18n::style::lend(None, crate::mac::icon_load_px);
        SCALE.set(scale);
        -main
    };
    if (scale - BASE.get()).abs() < 0.01 && px == main_px {
        return fallback;
    }
    let key = if px == 0 { (scale * 100.0).round() as i32 } else { px };
    let ic = match b.pin {
        Some(p) => {
            let pin = PINS.with_borrow(|pins| pins.get(p).map(|p| (p.lnk.clone(), p.target.clone(), p.file_manager)));
            pin.map_or(null_mut(), |(lnk, target, file_manager)| {
                // the pin of a file manager that replaces Explorer takes its icon from that program, as `load_pins` does
                let lnk = if file_manager { wide(&target) } else { lnk };
                let name = format!("pin:{}", wstr_of(&lnk));
                if let Some(ic) = ICONS.with_borrow(|m| m.get(&key).and_then(|m| m.get(&name)).copied()) {
                    return ic;
                }
                let ic = lnk_icon(&lnk, &target);
                ICONS.with_borrow_mut(|m| m.entry(key).or_default().insert(name, ic));
                ic
            })
        }
        None => match b.wins.first() {
            Some(&w) => {
                // win_icon fills EXE_ICONS: lend it this scale's cache for the call
                let mut mine = ICONS.with_borrow_mut(|m| m.remove(&key)).unwrap_or_default();
                EXE_ICONS.with_borrow_mut(|e| std::mem::swap(e, &mut mine));
                let ic = win_icon(w, &win_aumid(w));
                EXE_ICONS.with_borrow_mut(|e| std::mem::swap(e, &mut mine));
                ICONS.with_borrow_mut(|m| m.insert(key, mine));
                ic
            }
            None => null_mut(),
        },
    };
    if ic.is_null() { fallback } else { ic }
}
