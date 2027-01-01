use super::*;

pub(super) unsafe fn open(hw: HWND, k: Kind, x: i32, y: i32) -> LRESULT {
    match (k, act_at(k, x, y)) {
        (Kind::Mixer, _) => mixer::context::show(hw, x, y),
        (Kind::Start, Some((_, Act::App(i)))) => app_menu(hw, i, x, y),
        (Kind::Start, Some((_, Act::Fav(ai)))) => app_menu_of(hw, ai, x, y), // a tile has the menu of its app
        (Kind::Start, Some((_, Act::PinItem(idx)))) => {
            let path = lock_pins().items.get(idx).and_then(|it| match it {
                crate::start_pins::StartItem::App(p) => Some(p.clone()),
                crate::start_pins::StartItem::Group { .. } => None,
            });
            if let Some(path) = path {
                app_menu_path(hw, &path, x, y);
            }
        }
        (Kind::Start, Some((_, Act::PinGroupBackdrop))) => {
            close_pin_group(hw, true);
        }
        (Kind::Start, Some((_, Act::PinGroupMember(m)))) => {
            commit_group_rename(hw);
            let path = OPEN_PIN_GROUP.get().and_then(|og| {
                lock_pins().items.get(og.idx).and_then(|it| match it {
                    crate::start_pins::StartItem::Group { apps, .. } => apps.get(m).cloned(),
                    _ => None,
                })
            });
            if let Some(path) = path {
                app_menu_path(hw, &path, x, y);
            }
        }
        (Kind::Start, Some((_, Act::Power(1)))) if !crate::start_win7() => {
            power_menu_at(hw, POINT { x, y }, |x| crate::sleep_menu(x));
            return 0;
        }
        (Kind::Start, Some((_, Act::Power(2)))) if !crate::start_win7() => {
            power_menu_at(hw, POINT { x, y }, |x| crate::restart_menu(x));
            return 0;
        }
        (Kind::Wifi, Some((_, Act::Net(_) | Act::NetOff(_) | Act::Portal))) if PASS.with_borrow(|p| p.is_none()) => {
            let i = if let Some((_, Act::Net(i) | Act::NetOff(i))) = act_at(k, x, y) { i } else { NETS.with_borrow(|n| n.iter().position(|n| n.connected)).unwrap_or(0) };
            open_ctx(i, x, y);
        }
        (Kind::Start, _) if start_letters_active() => { close_start_letters(); }
        _ => {}
    }
    InvalidateRect(hw, null(), 0);
    0
}
