use super::*;

pub(in super::super) fn theme_for(p: &winrust_common::style::Pal, s: winrust_common::style::Style, custom: Option<[u32; 8]>, aurora_on: bool, card: u32) -> Theme {
    use winrust_common::style as st;
    let (good, warn, bad) = (st::GOOD, st::WARN, st::BAD);
    let custom_at = |i: usize| custom.and_then(|c| (c[i] != u32::MAX).then_some(c[i]));
    let custom_bg = custom_at(0);
    let (light, white) = (s.light(), rgb(255, 255, 255));
    if let Some(bg) = custom_bg {
        return Theme {
            bg, card, sep: p.line, hover: p.hover, accent: p.accent, fg: p.text, dim: p.dim, off: p.active,
            square: s.square(), glass: false, light, themed: false, online: None, good, warn, bad, on_accent: white,
        };
    }
    let base = st::ALL.iter().position(|&v| v == s).map_or(p, |i| &st::PALS[i]);
    let glass = glass::use_aurora(s, aurora_on);
    if !glass {
        let bg = glass::solid_base_color(p.bg, None);
        let up = |t: f32| mix(bg, base.text, t);
        return Theme { bg, card, sep: custom_at(1).unwrap_or_else(|| up(0.1)), hover: custom_at(2).unwrap_or_else(|| mix(card, base.text, 0.045)), accent: p.accent, fg: p.text, dim: p.dim, off: custom_at(3).unwrap_or_else(|| up(0.2)), square: s.square(), glass, light, themed: false, online: None, good, warn, bad, on_accent: white };
    }
    // the slate of the glass; the solid colours stand in where nothing shines through
    let bg = glass::solid_base_color(if light { rgb(220, 228, 242) } else { rgb(34, 40, 58) }, None);
    let card = mix(bg, white, if light { 0.72 } else { 0.10 });
    let accent = custom_at(4).unwrap_or_else(|| if light { p.accent } else { mix(p.accent, white, 0.42) });
    Theme { bg, card, sep: custom_at(1).unwrap_or_else(|| mix(card, base.text, 0.14)), hover: custom_at(2).unwrap_or_else(|| mix(card, base.text, 0.08)), accent, fg: p.text, dim: custom_at(6).unwrap_or_else(|| mix(bg, base.text, 0.66)), off: custom_at(3).unwrap_or_else(|| mix(card, base.text, 0.22)), square: s.square(), glass, light, themed: false, online: None, good, warn, bad, on_accent: white }
}

pub(in super::super) fn theme() -> Theme {
    use winrust_common::style as st;
    if st::desktop::automatic() {
        let s = st::desktop::windows_style();
        let p = &st::PALS[st::ALL.iter().position(|&v| v == s).unwrap_or(0)];
        let mut t = theme_for(p, s, None, glass::aurora_enabled(), mix(p.bg, p.text, 0.055));
        t.accent = st::desktop::accent(t.accent);
        let [r, g, b, _] = t.accent.to_le_bytes().map(u32::from);
        if 299 * r + 587 * g + 114 * b > 145_000 { t.on_accent = rgb(18, 18, 20); }
        return t;
    }
    let s = st::style();
    if let Some(at) = st::atmos::current() {
        let p = at.pal;
        return Theme {
            themed: true, online: Some(at.online), good: at.good, warn: at.warn, bad: at.bad, on_accent: p.bg,
            bg: p.bg, card: at.surface, sep: p.line, hover: p.hover, accent: p.accent,
            fg: p.text, dim: p.dim, off: mix(p.bg, p.text, 0.24), square: s.square(), glass: false, light: false,
        };
    }
    theme_for(st::pal(), s, st::custom_colors(), glass::aurora_enabled(), st::card())
}
