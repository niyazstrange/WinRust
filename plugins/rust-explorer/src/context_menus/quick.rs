use super::*;

/// The short menu for the selection: WinRust's own, so it shows at once. `extra` = the items the long menu has on top,
/// their labels are reused here. Returns `(picked_id, share_entries, goto_entries)` (id 0: none).
pub(in super::super) fn quick_menu(h: HWND, paths: &[PathBuf], extra: &[(u32, &str)], shortcut: bool, at: Option<POINT>) -> (u32, Vec<share::ShareEntry>, Vec<goto::GotoEntry>) {
    let single = paths.len() == 1;
    unsafe {
        let m = CreatePopupMenu();
        let add = |id: u32, glyph: &'static str, label: &str| menu::item(m, id as usize, glyph, label, false);
        let reuse = |id: u32, glyph: &'static str| if let Some(&(_, label)) = extra.iter().find(|e| e.0 == id) { add(id, glyph, label) };
        if paths.len() <= MOST || paths.iter().all(|p| p.is_file()) {
            add(MENU_OPEN, "\u{E8E5}", open_label());
        }
        // the short menu lacked what Windows' own offers on programs and scripts (#1376)
        let link_tgt = if single { link_target(&paths[0]) } else { None };
        if let [p] = paths {
            let (run, edit) = script_verbs(p);
            let run = run || link_tgt.as_deref().is_some_and(|t| t.is_file() && script_verbs(t).0);
            if run && p.is_file() {
                add(MENU_RUNAS, "\u{E7EF}", tr!("rust_explorer.run_as_administrator"));
            }
            if edit && p.is_file() {
                add(MENU_EDIT, "\u{E70F}", tr!("rust_explorer.edit_2"));
            }
            if p.is_file() && p.extension().is_some_and(|e| e.eq_ignore_ascii_case("ps1")) {
                add(MENU_PS_RUN, "\u{E756}", tr!("rust_explorer.run_with_powershell"));
            }
        }
        reuse(MENU_OPEN_TAB, "\u{E8A7}");
        if single && paths[0].is_file() {
            add(MENU_OPEN_WITH, "\u{E7AC}", tr!("rust_explorer.open_with"));
        }
        reuse(MENU_WALLPAPER, "\u{E7F4}");
        for i in 0..WALLPAPER_SCREENS as u32 { reuse(MENU_WALLPAPER_SCREEN + i, "\u{E7F4}"); }
        reuse(MENU_LOCATION, "\u{E838}");
        reuse(MENU_LOCATION_WIN, "\u{E8A7}");
        menu::sep(m);
        add(MENU_CUT, "\u{E8C6}", tr!("rust_explorer.cut"));
        add(MENU_COPY, "\u{E8C8}", tr!("rust_explorer.copy_3"));
        add(MENU_COPY_PATH, "\u{E71B}", copy_path_label());
        let share_entries = share::append_submenu(m, paths);
        let goto_entries = goto::append_submenu(m, paths, None);
        if shortcut {
            add(MENU_SHORTCUT, "\u{E71B}", create_shortcut_label()); // Windows' own is in the long menu only (#1888)
            add(MENU_SHORTCUT_DESKTOP, "\u{E71B}", send_to_desktop_label());
        }
        reuse(MENU_RENAME, "\u{E8AC}");
        menu::item_key(m, MENU_DELETE as usize, "\u{E74D}", delete_label(), 'D');
        menu::sep(m);
        reuse(MENU_EXTRACT, "\u{E896}");
        reuse(MENU_ZIP, "\u{E8B7}");
        reuse(if extra.iter().any(|e| e.0 == MENU_TERM) { MENU_TERM } else { MENU_CMD }, "\u{E756}");
        for &(id, label) in extra { if terminals::is_custom_term_id(id) { add(id, "\u{E756}", label); } }
        reuse(MENU_CODE, "\u{E943}");
        reuse(MENU_PIN, "\u{E718}");
        reuse(MENU_START_PIN, "\u{E718}");
        let _spots = extra.iter().any(|e| e.0 == MENU_LABEL).then(|| labels::append(m, &paths[0]));
        menu::sep(m);
        reuse(MENU_CALC_SIZE, "\u{E9D9}");
        reuse(MENU_CHECKSUM, "\u{E928}");
        add(MENU_PROPERTIES, "\u{E946}", properties_label());
        add(MENU_MORE, "\u{E712}", more_label());
        (menu::track_at(h, m, at) as u32, share_entries, goto_entries)
    }
}
