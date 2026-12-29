use super::*;

/// The dragged files are items of the Recycle Bin.
pub(in super::super) fn from_bin(paths: &[PathBuf]) -> bool { !paths.is_empty() && paths.iter().all(|p| crate::recycle::bin_item(p).is_some()) }

/// Puts the bin's items `paths` into `to` under their own names: a plain move would bring the raw "$R..." files.
pub(in super::super) fn restore_dropped(main: isize, paths: &[PathBuf], to: &Path) -> Result<()> {
    let failed = paths.iter().filter(|p| crate::recycle::restore_into(p, to).is_err()).count();
    unsafe { let _ = PostMessageW(Some(HWND(main as *mut c_void)), crate::WM_APP, WPARAM(0), LPARAM(0)); }
    if failed == 0 { Ok(()) } else { Err(E_FAIL.into()) }
}
