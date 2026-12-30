//! A miniature of Smooth's app island and media pill on the taskbar card.
use super::*;

pub(super) unsafe fn draw(ui: &Ui, i: usize, s: &State, hover: Option<usize>, keep_ws: bool) {
    let (l, b, icons) = (s.look(i), part_box("topbar"), winrust_common::style::icon_face());
    let hot = hover == Some(ID_CHECK + i) || hover == Some(ID_GEAR + i) || hover == Some(ID_HELP + i);
    let (bg, fg) = if l.on { (rgb(21, 24, 27), LIT) } else { (rgb(227, 232, 238), INK) };
    ui.shape(b, 0.0, argb(if hot { lerp(bg, GREY, 0.2) } else { bg }, 255));
    ui.shape([b[0], b[1], b[0] + 3.5, b[3]], 0.0, argb(AMBER_RISK, 255));
    if l.now {
        ui.shape([b[0], b[1], b[2], b[1] + 3.0], 0.0, argb(rgb(255, 255, 255), 90 + (165.0 * pulse()) as u8));
    }
    ui.text_in(mark(&l), [14.0, b[1], 32.0, b[3]], 12.0, 400, fg, DT_CENTER | DT_VCENTER | DT_SINGLELINE, icons);
    let preview = l.on && SMOOTH_SELECTED.load(Relaxed);
    let bar = if !l.on { "Windows" } else if preview { "Smooth" } else { "WinRust" };
    let name = format!("{} · {bar}", PLUGINS[i].title.get());
    ui.text(&name, [40.0, b[1] + 4.0, 380.0, b[1] + 24.0], 12.5, 600, fg, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    let sub = if preview { description() } else { plugin_info("topbar", keep_ws).sub };
    ui.text(sub, [40.0, b[1] + 23.0, 380.0, b[3] - 4.0], 10.5, 400, if l.on { SUB_ON } else { INK_MUTED }, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    if preview {
        islands(ui, (b[1] + b[3]) / 2.0, icons);
    } else {
        for (k, g) in ["\u{E80A}", "\u{E721}", "\u{E8B7}", "\u{E774}", "\u{E715}"].into_iter().enumerate() {
            let x = DESK_W / 2.0 + (k as f32 - 2.0) * 36.0;
            ui.text_in(g, [x - 14.0, b[1], x + 14.0, b[3]], 17.0, 400, fg, DT_CENTER | DT_VCENTER | DT_SINGLELINE, icons);
        }
    }
    let help = help_box("topbar");
    let gear = gear_box("topbar");
    if let Some((word, bad)) = l.word {
        ui.text(word, [600.0, b[1], help[0] - 10.0, b[3]], 12.0, 600, word_color(l.on, bad), DT_RIGHT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    }
    if l.faded {
        ui.shape(b, 0.0, argb(rgb(22, 62, 98), 170));
    }
    if s.page == 0 {
        let hfg = if hover == Some(ID_HELP + i) || INFO_OPEN.get() == Some(i) { ACCENT } else { fg };
        ui.text("?", help, 13.5, 700, hfg, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        if !s.upd {
            ui.text_in("\u{E713}", gear, 15.0, 400, if hover == Some(ID_GEAR + i) { ACCENT } else { fg }, DT_CENTER | DT_VCENTER | DT_SINGLELINE, icons);
        }
    }
}

fn description() -> &'static str {
    t!("Стеклянная панель, Пуск и медиаплеер", "Glass taskbar, Start menu and media controls",
        ja: "ガラス調のタスクバー、スタート、メディア操作", pt: "Barra de vidro, Iniciar e controles de mídia",
        zh: "磨砂玻璃任务栏、开始菜单和媒体控制", cs: "Skleněná lišta, nabídka Start a ovládání médií",
        es: "Barra de cristal, Inicio y controles multimedia", de: "Glasleiste, Startmenü und Mediensteuerung",
        fr: "Barre vitrée, menu Démarrer et commandes multimédias", tr: "Cam görev çubuğu, Başlat ve medya denetimleri",
        tw: "霧面玻璃工作列、開始功能表和媒體控制", ko: "유리 효과 작업 표시줄, 시작 메뉴 및 미디어 제어",
        uk: "Скляна панель, Пуск і керування медіа", ar: "شريط مهام زجاجي وقائمة ابدأ وعناصر تحكم بالوسائط",
        pl: "Szklany pasek, menu Start i sterowanie multimediami")
}

unsafe fn islands(ui: &Ui, y: f32, icons: &str) {
    let x = DESK_W / 2.0;
    let pearl = rgb(234, 245, 255);
    for (left, right) in [(-95.0, 5.0), (11.0, 95.0)] {
        ui.shape([x + left, y - 15.0, x + right, y + 15.0], 15.0, argb(pearl, 82));
        ui.shape([x + left + 1.0, y - 14.0, x + right - 1.0, y + 14.0], 14.0, argb(rgb(49, 64, 85), 255));
    }
    let flags = DT_CENTER | DT_VCENTER | DT_SINGLELINE;
    for (offset, glyph) in [(-73.0, "\u{E80A}"), (-45.0, "\u{E721}"), (-17.0, "\u{E8B7}"), (32.0, "\u{E8D6}")] {
        let cx = x + offset;
        ui.text_in(glyph, [cx - 12.0, y - 12.0, cx + 12.0, y + 12.0], 14.0, 400, pearl, flags, icons);
    }
    for (i, half) in [3.0, 6.0, 4.0, 8.0, 5.0, 3.0].into_iter().enumerate() {
        let left = x + 48.0 + i as f32 * 6.0;
        ui.shape([left, y - half, left + 3.0, y + half], 1.5, argb(rgb(122, 222, 207), 255));
    }
}
