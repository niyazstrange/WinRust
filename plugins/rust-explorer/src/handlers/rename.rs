use super::*;

pub(in super::super) fn bad_name_text() -> &'static str { t!("Имя файла не может содержать ни один из следующих символов:\n\\ / : * ? \" < > |", "A file name can't contain any of the following characters:\n\\ / : * ? \" < > |", ar: "لا يمكن أن يحتوي اسم ملف على أي من الأحرف التالية:\n\\ / : * ؟ \" < > |", ja: "ファイル名に次の文字を含めることはできません:\n\\ / : * ? \" < > |", pt: "Um nome de arquivo não pode conter nenhum dos seguintes caracteres:\n\\ / : * ? \" < > |", zh: "文件名不能包含以下任何字符:\n\\ / : * ? \" < > |", es: "Un nombre de archivo no puede contener ninguno de los siguientes caracteres:\n\\ / : * ? \" < > |", de: "Ein Dateiname darf keines der folgenden Zeichen enthalten:\n\\ / : * ? \" < > |", fr: "Un nom de fichier ne peut contenir aucun des caractères suivants :\n\\ / : * ? \" < > |", tr: "Dosya adı aşağıdaki karakterlerden hiçbirini içeremez:\n\\ / : * ? \" < > |", tw: "檔案名稱不能包含以下任何字元:\n\\ / : * ? \" < > |", uk: "Ім'я файлу не може містити жодного з таких символів:\n\\ / : * ? \" < > |", pl: "Nazwa pliku nie może zawierać żadnego z następujących znaków:\n\\ / : * ? \" < > |") }

/// A rename typed with bad characters was refused: say why (as Explorer does), then reopen the editor on the same row;
/// LVN_BEGINLABELEDIT puts the typed text back and selects it (#683).
pub(in super::super) unsafe fn retry_rename(h: HWND) {
    let Some((i, _, _)) = RETRY.with_borrow(|r| r.clone()) else { return };
    warn(h, bad_name_text());
    let list = ST.with_borrow(|st| st.list);
    SetFocus(list);
    put(list, LVM_EDITLABELW, i, 0); // LVN_BEGINLABELEDIT consumes RETRY and restores the text
    RETRY.with_borrow_mut(|r| *r = None); // still there: the editor never opened, do not restore it on a later rename
}

/// A rename finished in a folder window: change that row where it stands (name, label, icon), as Explorer does,
/// so the list keeps its order and the selection. Only the row is repainted once the label box is gone (`WM_RENAMED`).
pub(super) unsafe fn renamed(h: HWND, old: &str, from: &Path, new: &str, dir: &Path, is_dir: bool) {
    // while the shell asks about a taken name, rows can move and another folder can open: go by folder and old name, never by the index
    let row = ST.with_borrow(|st| if st.dir == dir { st.rows.iter().position(|r| !r.hdr && r.name == old) } else { None });
    let Some(i) = row else { PostMessageW(h, WM_APP, 0, 0); return; };
    let stored = if Path::new(old).is_absolute() { from.with_file_name(new).to_string_lossy().into_owned() } else { new.to_string() };
    let ext = |n: &str| Path::new(n).extension().map(|e| e.to_string_lossy().to_lowercase());
    let retype = ext(old) != ext(new);
    let known_size = ST.with_borrow_mut(|st| {
        let r = st.rows.get_mut(i)?;
        r.name = stored.clone();
        r.icon = -1; // another extension is another file type: ask for its icon again
        let freed = if retype || r.thumb == -1 || r.thumb == listing::pictures::NO_THUMB {
            let old_slot = std::mem::replace(&mut r.thumb, -2);
            (old_slot >= 0).then_some(old_slot)
        } else { None };
        if let Some(l) = st.labels.get_mut(i) { l.clear(); }
        Some((r.time, r.size, freed))
    });
    let Some((time, size, freed)) = known_size else { return };
    if let Some(slot) = freed { listing::pictures::release(vec![slot]); }
    listing::pictures::forget_paths(&[from.to_path_buf(), crate::exact::row_path(dir, &stored)]);
    SEEN_CHANGE.set(changed_at(dir)); // the folder's own change is this rename: do not reload and re-sort for it
    ABSORB_POLLS.set(2); // the folder's write time can land after the rename returns: take it late without a reload
    if is_dir && size != SIZE_UNKNOWN { remember_size(&dir.join(&stored), time, size); }
    if let Err(payload) = wm::RENAMED.post(h as isize, (i, stored)) { show_renamed(payload); }
}

/// Shows the new name of row `i` after the rename box closed: the grouped icon list keeps its items' text outside
/// the callback, the rest ask for the text themselves on the repaint caused by `LVM_REDRAWITEMS`.
pub(in super::super) unsafe fn show_renamed((i, name): (usize, String)) {
    let (list, grouped) = ST.with_borrow(|st| (st.list, st.grouped_icons));
    if !ST.with_borrow(|st| st.rows.get(i).is_some_and(|r| r.name == name)) { return; }
    if grouped {
        let name = shown_name(&name, false);
        let mut text = w(&name);
        icon_group_label(i, name);
        let mut it: LVITEMW = std::mem::zeroed();
        it.mask = LVIF_TEXT;
        it.iItem = i as i32;
        it.pszText = text.as_mut_ptr();
        put(list, LVM_SETITEMTEXTW, i, &it as *const _ as isize);
    }
    put(list, LVM_REDRAWITEMS, i, i as isize);
    details::refresh(); // the pane shows the name too
}
