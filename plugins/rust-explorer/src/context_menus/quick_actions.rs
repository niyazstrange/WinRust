use super::*;

/// The toolbar's New menu. `at`: the screen point under the button (None: at the pointer).
pub(in super::super) fn new_menu(h: HWND, at: Option<POINT>) {
    unsafe {
        let m = CreatePopupMenu();
        let choices = newfile::populate(m);
        let id = menu::track_at(h, m, at);
        choices.run(h, id);
    }
}

/// The menu for rows inside a zip. They are no shell items, so this is a small menu of our own.
pub(in super::super) fn zip_menu(h: HWND, paths: &[PathBuf], at: Option<POINT>) {
    let id = unsafe {
        let m = CreatePopupMenu();
        let items = [
            (1usize, "\u{E8E5}", tr!("rust_explorer.open_2")),
            (2, "\u{E8C8}", tr!("rust_explorer.copy_3")),
            (3, "\u{E896}", tr!("rust_explorer.extract_here")),
        ];
        for (i, glyph, label) in items { menu::item(m, i, glyph, label, false); }
        menu::track_at(h, m, at)
    };
    let Some((arc, names)) = zip_names(paths) else { return };
    match id {
        1 => if let [p] = paths {
            let is_dir = ST.with_borrow(|st| st.rows.iter().any(|r| r.dir && crate::exact::row_path(&st.dir, &r.name) == *p));
            unsafe { activate(h, p.clone(), is_dir) };
        },
        2 => copy_paths(h, paths, false),
        3 => {
            // next to the archive, in a new folder named after it
            let (Some(parent), Some(stem)) = (arc.parent(), arc.file_stem()) else { return };
            let out = jobs::free_name(parent, &stem.to_string_lossy(), true);
            jobs::extract_names(h as isize, arc, names, out);
        }
        _ => {}
    }
}
