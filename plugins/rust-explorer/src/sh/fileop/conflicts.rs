use super::*;

// Use the provider's file names, not display labels (which can hide extensions) or parsing IDs.
pub(super) fn provider_conflicts(folder: &IShellItem, paths: &[PathBuf]) -> Option<Vec<bool>> { unsafe {
    use std::collections::HashMap;
    use windows::Win32::System::SystemServices::SFGAO_FOLDER;
    const FILE_NAME: PROPERTYKEY = PROPERTYKEY { fmtid: GUID::from_u128(0x41cf5ae0_f75a_4806_bd87_59c7d9248eb9), pid: 100 }; // System.FileName
    let sources: Vec<_> = paths.iter().map(|p| {
        (p.is_absolute() && crate::copy_conflicts::regular(&std::fs::symlink_metadata(p).ok()?)).then_some(())?;
        p.file_name()?.to_str()
    }).collect::<Option<_>>()?;
    let sf: IShellFolder = folder.BindToHandler(None, &BHID_SFObject).ok()?;
    let flags = SHCONTF_FOLDERS.0 | SHCONTF_NONFOLDERS.0 | SHCONTF_INCLUDEHIDDEN.0 | SHCONTF_INCLUDESUPERHIDDEN.0;
    let mut iter = None;
    let hr = sf.EnumObjects(HWND::default(), flags as u32, &mut iter);
    if hr == S_FALSE && iter.is_none() { return Some(vec![false; paths.len()]); }
    if hr != S_OK { return None; }
    let iter = iter?;
    let mut names = HashMap::with_capacity(sources.len());
    for &source in &sources {
        if names.insert(source.to_lowercase(), (source, false)).is_some() { return None; }
    }
    loop {
        let mut pidls = Pidls(vec![std::ptr::null_mut(); 32]);
        let mut n = 0;
        let hr = iter.Next(&mut pidls.0, Some(&mut n));
        let n = n as usize;
        // A Shell folder may return a short, nonempty S_OK batch. Only S_FALSE marks the end.
        if !((hr == S_OK && (1..=pidls.0.len()).contains(&n)) || (hr == S_FALSE && n < pidls.0.len())) { return None; }
        for &pidl in &pidls.0[..n] {
            if pidl.is_null() { return None; }
            let child: IShellItem2 = SHCreateItemWithParent(None, &sf, pidl).ok()?;
            let value = child.GetString(&FILE_NAME).ok()?;
            if value.is_null() { return None; }
            let name = value.to_string();
            CoTaskMemFree(Some(value.0.cast()));
            let name = name.ok()?;
            if Path::new(&name).file_name()?.to_str()? != name { return None; }
            if let Some((source, taken)) = names.get_mut(&name.to_lowercase()) {
                if *taken || *source != name || child.GetAttributes(SFGAO_FOLDER).ok()?.contains(SFGAO_FOLDER) { return None; }
                *taken = true;
            }
        }
        if hr == S_FALSE { break; } // Never use a partial result after an error.
    }
    Some(sources.into_iter().map(|source| names[&source.to_lowercase()].1).collect())
} }

#[cfg(test)]
pub fn test_provider_conflicts(dir: &PathBuf, files: &[PathBuf]) -> Option<Vec<bool>> { unsafe {
    OleInitialize(None).unwrap();
    let result = item(dir).ok().and_then(|d| provider_conflicts(&d, files));
    OleUninitialize();
    result
} }
