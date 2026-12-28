use super::*;

// Directory entries give the actual spelling on Windows, including case-only renames.
fn rename_names(from: &Path, new: &str) -> Option<(bool, bool)> {
    let old = from.file_name()?;
    let mut found = (false, false);
    for entry in fs::read_dir(from.parent()?).ok()? {
        let name = entry.ok()?.file_name();
        found.0 |= name.as_os_str() == old;
        found.1 |= name.as_os_str() == std::ffi::OsStr::new(new);
    }
    Some(found)
}

// Keep the source handle open through the Shell rename, without blocking rename or following links.
pub(in super::super) fn rename_entry(path: &Path) -> Option<(fs::File, (u64, [u8; 16]))> {
    use std::os::windows::{fs::OpenOptionsExt, io::AsRawHandle};
    use windows_sys::Win32::Storage::FileSystem::*;
    let file = fs::OpenOptions::new().access_mode(FILE_READ_ATTRIBUTES)
        .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT).open(crate::exact::exact(path)).ok()?;
    let mut info = FILE_ID_INFO::default();
    if unsafe { GetFileInformationByHandleEx(file.as_raw_handle() as _, FileIdInfo, (&raw mut info).cast(), size_of::<FILE_ID_INFO>() as u32) } == 0
        || info.FileId.Identifier == [0; 16] { return None; }
    Some((file, (info.VolumeSerialNumber, info.FileId.Identifier)))
}

pub(in super::super) fn rename_file(h: HWND, from: &PathBuf, new: &str) -> (sh::Outcome, Option<String>) {
    if !desk() { return sh::rename(h as _, from, new); }
    let was_renaming = RENAMING.swap(true, Relaxed);
    let old = ST.with_borrow(|st| st.rows.iter().find(|r| crate::exact::row_path(&st.dir, &r.name) == *from).map(|r| r.name.clone()))
        .filter(|_| rename_names(from, new) == Some((true, false)));
    let before = old.as_ref().and_then(|_| rename_entry(from));
    let (outcome, name) = sh::rename(h as _, from, new);
    if let Some((old, actual_name)) = old.zip(name.as_deref()).filter(|(_, n)| matches!(&outcome, sh::Outcome::Done)
        && rename_names(from, n) == Some((false, true))
        && before.as_ref().is_some_and(|(_, id)| rename_entry(&from.with_file_name(n)).is_some_and(|(_, actual)| actual == *id))) {
        let to = from.with_file_name(actual_name);
        let stored = if Path::new(&old).is_absolute() { to.to_string_lossy().into_owned() } else { actual_name.to_string() };
        layouts::rename_position(h, &old, &stored);
    }
    RENAMING.store(was_renaming, Relaxed);
    (outcome, name)
}
