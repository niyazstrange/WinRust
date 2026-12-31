use super::*;

pub(crate) unsafe fn step_nav_anim(h: HWND) {
    let t = now();
    let prev = NAV_ANIM_T.replace(t);
    let dt = if prev == 0 { 0.008 } else { ((t.saturating_sub(prev)) as f32 / 1000.0).clamp(0.002, 0.05) };
    let target = nav_w_cur() as f32;
    let cur = nav_w_vis();
    let diff = target - cur;
    if diff.abs() <= 0.6 {
        NAV_W_VIS.set(target);
        stop_nav_anim(h);
    } else {
        let alpha = 1.0 - (-dt * 42.0).exp();
        NAV_W_VIS.set(cur + diff * alpha);
        winrust_common::frames::next(h, 5);
    }
    let mut pr: RECT = std::mem::zeroed();
    GetClientRect(GetParent(h), &mut pr);
    layout_nav_and_list(pr.right, pr.bottom);
}
