use super::*;

/// Transfers a Unicode text block to the clipboard only after preparing it successfully.
pub(super) fn copy_text(hwnd: HWND, text: &str) -> bool {
    use windows_sys::Win32::{Foundation::GlobalFree, System::{DataExchange::*, Memory::*}};
    const CF_UNICODETEXT: u32 = 13;
    let text = wide(text);
    unsafe {
        let block = GlobalAlloc(GMEM_MOVEABLE, text.len() * std::mem::size_of::<u16>());
        if block.is_null() { return false; }
        let dest = GlobalLock(block);
        if dest.is_null() {
            GlobalFree(block);
            return false;
        }
        std::ptr::copy_nonoverlapping(text.as_ptr(), dest.cast::<u16>(), text.len());
        GlobalUnlock(block);
        if OpenClipboard(hwnd) == 0 {
            GlobalFree(block);
            return false;
        }
        let copied = EmptyClipboard() != 0 && !SetClipboardData(CF_UNICODETEXT, block).is_null();
        CloseClipboard();
        if !copied { GlobalFree(block); } // otherwise the clipboard owns it
        copied
    }
}
