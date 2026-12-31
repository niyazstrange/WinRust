use super::*;

pub(super) unsafe fn key(k: &KBDLLHOOKSTRUCT, w: WPARAM, down0: bool) -> bool {
    if k.vkCode == VK_F1 as u32 {
        let modified = [VK_CONTROL, VK_SHIFT, VK_MENU, VK_LWIN, VK_RWIN].iter().any(|&v| GetAsyncKeyState(v as i32) < 0);
        if suppress_help(w == WM_KEYDOWN as usize, modified, HELP_ENABLED.load(Relaxed), BLOCK_F1.load(Relaxed)) {
            return true;
        }
    }
    // Auto-repeat must not flash a second state. Each lock is independent.
    if is_lock_key(k.vkCode) {
        static CAPS: AtomicBool = AtomicBool::new(false);
        static NUM: AtomicBool = AtomicBool::new(false);
        static SCROLL: AtomicBool = AtomicBool::new(false);
        let held = match k.vkCode as u16 { VK_NUMLOCK => &NUM, VK_SCROLL => &SCROLL, _ => &CAPS };
        if lock_pressed(held, down0) { island::keys(k.vkCode as usize); }
    } else if down0 && [VK_VOLUME_UP, VK_VOLUME_DOWN, VK_VOLUME_MUTE].iter().any(|&vk| k.vkCode == vk as u32) {
        island::keys(0);
    }
    false
}
