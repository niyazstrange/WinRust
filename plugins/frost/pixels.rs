//! GDI uses COLORREF (BGR) and usually clears alpha. The compositor expects
//! premultiplied BGRA. Only the two explicitly designated surface inks transmit
//! the backdrop. Glyphs, dividers, selection and other paint stay opaque.
use super::material;

pub(super) struct Inks {
    base: u32,
    surface: u32,
    coat: u32,
    raised: u32,
}

fn premultiply(rgb: u32, opacity: f32) -> u32 {
    let a = (opacity * 255.0).round() as u32;
    let component = |shift: u32| (((rgb >> shift & 255) * a + 127) / 255) << shift;
    (a << 24) | component(16) | component(8) | component(0)
}

impl Inks {
    pub(super) fn new(dark: bool, base: u32, surface: u32) -> Self {
        let base = base.swap_bytes() >> 8;
        let surface = surface.swap_bytes() >> 8;
        let tint = material::coating(dark, if dark { 0.68 } else { 0.24 });
        Self { base, surface, coat: premultiply(base, tint), raised: premultiply(surface, tint + 0.20) }
    }

    pub(super) fn paint(&self, pixels: &mut [u32]) {
        for px in pixels {
            let rgb = *px & 0xffffff;
            *px = if rgb == self.base { self.coat } else if rgb == self.surface { self.raised } else { rgb | 0xff000000 };
        }
    }
}

#[test]
fn only_material_inks_let_the_backdrop_through() {
    let mut pixels = [0xff204080, 0x101010, 0xffffff, 0, 0x00804020];
    Inks::new(true, 0x804020, 0x101010).paint(&mut pixels);
    assert_eq!(pixels[0] >> 24, 137);
    assert_eq!(pixels[0] & 255, 69);
    assert_eq!(pixels[1] >> 24, 188);
    assert_eq!(&pixels[2..], &[0xffffffff, 0xff000000, 0xff804020]);
    Inks::new(false, 0xffffff, 0).paint(&mut pixels);
    assert_eq!(pixels[2], 0x3d3d3d3d);
}
