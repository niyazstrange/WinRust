use super::*;

/// A `$I` file: u64 version (1 up to Windows 8, 2 since Windows 10), u64 size, u64 FILETIME of the deletion, then the
/// original path: version 1 a fixed 260 chars, version 2 a u32 length (chars with the nul) and the chars.
pub fn parse_info(b: &[u8]) -> Option<(u64, u64, String)> {
    let u = |o: usize| b.get(o..o + 8).map(|s| u64::from_le_bytes(s.try_into().unwrap()));
    let (ver, size, time) = (u(0)?, u(8)?, u(16)?);
    let (start, n): (usize, usize) = match ver {
        1 => (24, 260),
        2 => (28, u32::from_le_bytes(b.get(24..28)?.try_into().ok()?) as usize),
        _ => return None,
    };
    let raw = b.get(start..start.checked_add(n.checked_mul(2)?)?)?;
    let chars: Vec<u16> = raw.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes([c[0], c[1]])).take_while(|&c| c != 0).collect();
    (!chars.is_empty()).then(|| (size, time, String::from_utf16_lossy(&chars)))
}

/// Reads a `$I` file with one open and one read into a stack buffer. `fs::read` asks for the size and grows a buffer,
/// which on 27k tiny files is a second call and an allocation each; longer ones (very long original paths) fall back.
pub(super) fn read_info(p: &Path) -> Option<Vec<u8>> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::{CreateFileW, ReadFile, FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING};
    let wide: Vec<u16> = p.as_os_str().encode_wide().chain([0]).collect();
    let h = unsafe { CreateFileW(wide.as_ptr(), GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE, ptr::null(), OPEN_EXISTING, 0, ptr::null_mut()) };
    if h == INVALID_HANDLE_VALUE { return None; }
    let mut buf = [0u8; 2048];
    let mut got = 0u32;
    let ok = unsafe { ReadFile(h, buf.as_mut_ptr().cast(), buf.len() as u32, &mut got, ptr::null_mut()) };
    unsafe { CloseHandle(h) };
    if ok == 0 { return None; }
    let n = got as usize;
    if n < buf.len() { return Some(buf[..n].to_vec()); }
    fs::read(p).ok()
}
