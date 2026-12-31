/// Applies pill mask coverage (`mask`) and animation fade (`anim_alpha`) on top of background/foreground
/// compositing (`bg_alpha < 255` fades only the pill background, keeping text and controls readable even at 0%).
pub(crate) fn composite_island_pixel(bg: u32, fg: u32, bg_alpha: u8, mask: u8, anim_alpha: u8) -> u32 {
    let scale = mask as u32 * anim_alpha as u32 / 255;
    if scale == 0 {
        return 0;
    }
    if bg_alpha == 255 {
        let (r, g, b) = (((fg >> 16) & 255) * scale / 255, ((fg >> 8) & 255) * scale / 255, (fg & 255) * scale / 255);
        return (scale << 24) | (r << 16) | (g << 8) | b;
    }
    let comp = crate::composite_pixel(bg, fg, bg_alpha);
    if scale == 255 {
        return comp;
    }
    let a = (comp >> 24) * scale / 255;
    let r = ((comp >> 16) & 255) * scale / 255;
    let g = ((comp >> 8) & 255) * scale / 255;
    let b = (comp & 255) * scale / 255;
    (a << 24) | (r << 16) | (g << 8) | b
}
