use super::*;

/// True when a `WH_KEYBOARD_LL` event was injected by `topbar` itself (`SendInput` / `keybd_event`).
/// External injected keys (e.g. Sunshine / Apollo at same or lower IL, macros, Precision Touchpad) return `false` (#3816).
pub(in super::super) fn is_own_injected(flags: u32, extra_info: usize) -> bool {
    flags & LLKHF_INJECTED != 0 && matches!(extra_info, SYNTH_TAG | PROBE_TAG)
}

/// True when a `WH_KEYBOARD_LL` event was injected by an external process (e.g. Sunshine / Apollo, same or lower IL).
pub(in super::super) fn is_external_injected(flags: u32, extra_info: usize) -> bool {
    flags & LLKHF_INJECTED != 0 && !is_own_injected(flags, extra_info)
}

/// True when `kb_hook` should run its Win-key, Alt+Tab, and capture/record tracking pipeline:
/// physical keys and external injected keys (Sunshine / Apollo), never `topbar`'s own synthetic input (#3816).
/// Elevated launchers and other non-capture shortcuts remain gated to physical input in `hook.rs` / `hook_shortcuts.rs`.
pub(in super::super) fn should_handle_hook_event(flags: u32, extra_info: usize) -> bool {
    !is_own_injected(flags, extra_info)
}

/// The modifiers Windows holds around the F22 it injects for a three-finger tap set to "Search": exactly Win+Ctrl+Shift.
pub(in super::super) fn touchpad_search_tap(mods: u32) -> bool {
    mods == sc::MOD_WIN | sc::MOD_CONTROL | sc::MOD_SHIFT
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) enum TouchpadGesture { Search, ShowDesktop, TaskView }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) enum InjectedAction { Pass, Swallow, Trigger(TouchpadGesture), MaskWinRelease }

/// Matches synthetic Win chords Windows' Precision Touchpad driver injects for multi-finger gestures:
/// 3/4-finger tap (`Win+Ctrl+Shift+F22`), swipe down (`Win+D`), and swipe up (`Win+Tab` when Explorer is absent).
pub(in super::super) fn match_touchpad_gesture(
    vk: u32,
    mods: u32,
    remote_fg: bool,
    explorer_up: bool,
) -> Option<TouchpadGesture> {
    if remote_fg {
        return None;
    }
    if vk == VK_F22 as u32 && touchpad_search_tap(mods) {
        Some(TouchpadGesture::Search)
    } else if vk == b'D' as u32 && mods == sc::MOD_WIN {
        Some(TouchpadGesture::ShowDesktop)
    } else if vk == VK_TAB as u32 && mods == sc::MOD_WIN && !explorer_up {
        Some(TouchpadGesture::TaskView)
    } else {
        None
    }
}

/// Tracks the held key and Win-release masking for injected Precision Touchpad gestures so repeats do not re-fire,
/// matching key-ups are swallowed even if Win releases first, and the injected Win release does not open stock Start.
pub(in super::super) fn step_injected_gesture(
    swallowed: &AtomicU32,
    mask_win: &AtomicBool,
    vk: u32,
    down: bool,
    gesture: Option<TouchpadGesture>,
) -> InjectedAction {
    let is_win = matches!(vk as u16, VK_LWIN | VK_RWIN);
    if !down {
        if is_win && mask_win.swap(false, Relaxed) {
            return InjectedAction::MaskWinRelease;
        }
        let matched = vk != 0 && swallowed.compare_exchange(vk, 0, Relaxed, Relaxed).is_ok();
        return if matched || gesture.is_some() { InjectedAction::Swallow } else { InjectedAction::Pass };
    }
    if is_win {
        swallowed.store(0, Relaxed);
        mask_win.store(false, Relaxed);
        return InjectedAction::Pass;
    }
    match gesture {
        Some(g) if swallowed.swap(vk, Relaxed) != vk => {
            mask_win.store(true, Relaxed);
            InjectedAction::Trigger(g)
        }
        Some(_) => InjectedAction::Swallow,
        None => {
            if vk != 0 {
                let _ = swallowed.compare_exchange(vk, 0, Relaxed, Relaxed);
            }
            InjectedAction::Pass
        }
    }
}
