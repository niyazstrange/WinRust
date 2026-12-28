use super::*;

pub(super) fn plain(data: &[u8]) -> String {
    let be = data.starts_with(b"\xfe\xff");
    if be || data.starts_with(b"\xff\xfe") {
        let unit = if be { u16::from_be_bytes } else { u16::from_le_bytes };
        let units: Vec<u16> = data[2..].as_chunks::<2>().0.iter().map(|c| unit(*c)).collect();
        return String::from_utf16_lossy(&units);
    }
    if data[..data.len().min(8192)].contains(&0) {
        return String::new();
    }
    if let Ok(s) = std::str::from_utf8(data) {
        return s.to_string();
    }
    // not UTF-8: the system's code page, and 1251 too, so Russian files are found on a Western system
    let mut s = ansi(data, CP_ACP);
    if unsafe { GetACP() } != 1251 {
        s.push('\0');
        s += &ansi(data, 1251);
    }
    s
}

fn ansi(data: &[u8], page: u32) -> String {
    let mut wide = vec![0u16; data.len()]; // one unit per byte at most
    let n = unsafe { MultiByteToWideChar(page, 0, data.as_ptr(), data.len() as i32, wide.as_mut_ptr(), wide.len() as i32) };
    String::from_utf16_lossy(&wide[..n.max(0) as usize])
}
