//! Clipboard history GDI card, swatch, link, file, and DIB preview painting.

use super::*;
use super::layout::*;
use super::pack::stretch;
use super::panel::{mk_font, view_query_cat};
use super::store::dib_dims;

unsafe fn draw_card_border(dc: HDC, r: RECT, fill_c: u32, border_c: u32, border_px: i32, rad: i32) {
    if crate::style().light() && !crate::style().square() {
        crate::fill(dc, RECT { top: r.top + crate::sc(1), bottom: r.bottom + crate::sc(2), ..r }, crate::mix(crate::pal().bg, crate::pal().dim, 0.16), rad);
    }
    crate::fill(dc, r, border_c, rad);
    let inner = RECT { left: r.left + border_px, top: r.top + border_px, right: r.right - border_px, bottom: r.bottom - border_px };
    if inner.right > inner.left && inner.bottom > inner.top {
        crate::fill(dc, inner, fill_c, (rad - border_px).max(0));
    }
}

unsafe fn draw_dib_preview(dc: HDC, thumb: &[u8], w: i32, h: i32, dst: RECT) {
    let Some((tw, th)) = dib_dims(thumb) else { return };
    let (dw, dh) = fit_image(w, h, dst.right - dst.left, dst.bottom - dst.top);
    let top = dst.top + ((dst.bottom - dst.top) - dh) / 2;
    let img_rc = RECT { left: dst.left, top, right: dst.left + dw, bottom: top + dh };
    let saved = SaveDC(dc);
    if !crate::style().square() {
        let rgn = CreateRoundRectRgn(img_rc.left, img_rc.top, img_rc.right + 1, img_rc.bottom + 1, crate::sc(8), crate::sc(8));
        if !rgn.is_null() { ExtSelectClipRgn(dc, rgn, RGN_AND); DeleteObject(rgn); }
    }
    stretch(dc, thumb, tw, th, img_rc);
    RestoreDC(dc, saved);
}

unsafe fn draw_text_card(dc: HDC, s: &str, content_r: RECT, f_body: HFONT, f_small: HFONT, f_glyph: HFONT, p: &winrust_common::style::Pal, card_edge: u32) {
    if let Some(col) = classify::parse_hex_color(s) {
        let sw = swatch_rect(content_r);
        draw_card_border(dc, sw, col, card_edge, 1, crate::sc(8));
        let tx = RECT { left: sw.right + crate::sc(12), ..content_r };
        SelectObject(dc, f_body);
        crate::text(dc, s.trim(), RECT { bottom: tx.top + crate::sc(26), ..tx }, p.text, DT_LEFT);
        SelectObject(dc, f_small);
        crate::text(dc, winrust_common::t!("Цвет", "Color", tw: "色彩"), RECT { top: tx.top + crate::sc(26), ..tx }, p.dim, DT_LEFT);
    } else if let Some(url) = classify::detect_url(s) {
        let badge = RECT { right: content_r.left + crate::sc(22), bottom: content_r.top + crate::sc(22), ..content_r };
        SelectObject(dc, f_glyph);
        crate::text(dc, "\u{E71B}", badge, p.accent, DT_CENTER);
        let tx = RECT { left: badge.right + crate::sc(6), ..content_r };
        SelectObject(dc, f_body);
        winrust_common::dwrite::draw_text(dc, &preview_text(url), tx, p.accent, DT_LEFT | DT_TOP | DT_WORDBREAK | DT_END_ELLIPSIS | DT_NOPREFIX);
    } else {
        SelectObject(dc, f_body);
        winrust_common::dwrite::draw_text(dc, &preview_text(s), content_r, p.text, DT_LEFT | DT_TOP | DT_WORDBREAK | DT_END_ELLIPSIS | DT_NOPREFIX);
    }
}

unsafe fn draw_files_card(dc: HDC, files: &[String], content_r: RECT, f_body: HFONT, f_small: HFONT, f_glyph: HFONT, p: &winrust_common::style::Pal) {
    let first = files.first().map(String::as_str).unwrap_or("");
    let glyph = if files.iter().any(|f| classify::is_image_file(f)) { "\u{E91B}" } else { "\u{E8A5}" };
    let icon_rc = RECT { right: content_r.left + crate::sc(24), bottom: content_r.top + crate::sc(26), ..content_r };
    SelectObject(dc, f_glyph);
    crate::text(dc, glyph, icon_rc, p.accent, DT_CENTER);
    let tx = RECT { left: icon_rc.right + crate::sc(8), ..content_r };
    let extra = files.len().saturating_sub(1);
    let title = if extra > 0 { format!("{} (+{extra})", classify::file_name(first)) } else { classify::file_name(first).to_string() };
    SelectObject(dc, f_body);
    crate::text(dc, &title, RECT { bottom: tx.top + crate::sc(26), ..tx }, p.text, DT_LEFT | DT_END_ELLIPSIS);
    SelectObject(dc, f_small);
    crate::text(dc, first, RECT { top: tx.top + crate::sc(26), ..tx }, p.dim, DT_LEFT | DT_END_ELLIPSIS);
}

pub(super) unsafe fn paint(hw: HWND) {
    let mut ps: PAINTSTRUCT = zeroed();
    let wdc = BeginPaint(hw, &mut ps);
    let mut cr: RECT = zeroed();
    GetClientRect(hw, &mut cr);
    let (w, h) = (cr.right.max(1), cr.bottom.max(1));
    let dc = CreateCompatibleDC(wdc);
    let bmp = CreateCompatibleBitmap(wdc, w, h);
    let old_bmp = SelectObject(dc, bmp);
    SetBkMode(dc, TRANSPARENT as i32);
    winrust_common::dwrite::begin_text_frame(dc, w, h);

    let p = crate::pal();
    let light = crate::style().light();
    let bg = p.bg;
    let card_bg = winrust_common::style::card();
    let card_hover = if light { crate::mix(card_bg, p.accent, 0.06) } else { crate::mix(card_bg, p.text, 0.05) };
    let card_edge = if light { crate::mix(bg, p.line, 0.9) } else { crate::mix(card_bg, p.text, 0.08) };
    let outer_edge = if light { crate::mix(bg, p.dim, 0.3) } else { crate::mix(bg, p.text, 0.12) };
    crate::fill(dc, cr, outer_edge, 0);
    let inner_cr = RECT { left: 1, top: 1, right: (w - 1).max(1), bottom: (h - 1).max(1) };
    crate::fill(dc, inner_cr, bg, 0);
    winrust_common::style::backdrop(dc, inner_cr, crate::sc(100) as f32 / 100.0);

    let ui = winrust_common::style::ui_face();
    let ico = winrust_common::style::icon_face();
    let f_title = mk_font(15, FW_SEMIBOLD as i32, ui);
    let f_body = mk_font(13, FW_NORMAL as i32, ui);
    let f_small = mk_font(11, FW_NORMAL as i32, ui);
    let f_btn = mk_font(11, FW_MEDIUM as i32, ui);
    let f_glyph = mk_font(13, FW_NORMAL as i32, ico);
    let f_glyph_lg = mk_font(16, FW_NORMAL as i32, ico);

    let (scroll, sel, hover) = PANEL.with_borrow(|st| st.as_ref().map_or((0, 0, None), |s| (s.scroll, s.sel, s.hover)));
    let (query, active_cat) = view_query_cat();
    let enabled = disk::is_enabled();

    crate::fill(dc, rc(PANEL_W / 2 - 18, 10, PANEL_W / 2 + 18, 13), crate::mix(bg, p.dim, 0.45), crate::sc(3));
    let close_rc = close_btn_rect();
    if hover == Some(Hit::Close) { crate::fill(dc, close_rc, crate::mix(bg, p.text, 0.10), crate::sc(6)); }
    SelectObject(dc, f_glyph);
    crate::text(dc, "\u{E711}", close_rc, if hover == Some(Hit::Close) { p.text } else { p.dim }, DT_CENTER);

    SelectObject(dc, f_glyph_lg);
    crate::text(dc, "\u{E77F}", rc(PAD_X, 29, PAD_X + 22, 55), p.accent, DT_CENTER);
    SelectObject(dc, f_title);
    let title = winrust_common::t!("Буфер обмена", "Clipboard", ar: "الحافظة", ja: "クリップボード", pt: "Área de transferência", zh: "剪贴板", es: "Portapapeles", de: "Zwischenablage", fr: "Presse-papiers", tr: "Pano", tw: "剪貼簿", uk: "Буфер обміну");
    crate::text(dc, title, rc(PAD_X + 26, 29, PANEL_W - PAD_X - 144, 55), p.text, DT_LEFT);

    let tog_rc = toggle_btn_rect();
    let tog_hot = hover == Some(Hit::Toggle);
    let tog_fill = if enabled { crate::mix(card_bg, p.accent, if tog_hot { 0.28 } else { 0.16 }) } else if tog_hot { crate::mix(card_bg, p.text, 0.08) } else { card_bg };
    draw_card_border(dc, tog_rc, tog_fill, if enabled { p.accent } else { card_edge }, 1, crate::sc(6));
    SelectObject(dc, f_btn);
    let tog_lbl = if enabled { winrust_common::t!("Вкл", "On", tw: "開") } else { winrust_common::t!("Выкл", "Off", tw: "關") };
    crate::text(dc, tog_lbl, tog_rc, if enabled { p.accent } else { p.dim }, DT_CENTER);

    // Search input box.
    let s_rc = search_rect();
    draw_card_border(dc, s_rc, card_bg, if query.is_empty() { card_edge } else { p.accent }, 1, crate::sc(7));
    SelectObject(dc, f_glyph);
    crate::text(dc, "\u{E721}", RECT { right: s_rc.left + crate::sc(28), ..s_rc }, p.dim, DT_CENTER);
    SelectObject(dc, f_body);
    let q_rc = RECT { left: s_rc.left + crate::sc(30), right: s_rc.right - crate::sc(10), ..s_rc };
    if query.is_empty() {
        crate::text(dc, winrust_common::t!("Поиск по истории…", "Type to filter…", tw: "輸入以篩選…"), q_rc, p.dim, DT_LEFT | DT_END_ELLIPSIS);
    } else {
        crate::text(dc, &query, q_rc, p.text, DT_LEFT | DT_END_ELLIPSIS);
    }

    // Category tabs (Ctrl+Tab).
    for (cat, trc) in tab_rects() {
        let on = cat == active_cat;
        let hot = hover == Some(Hit::Tab(cat));
        let fill_c = if on { crate::mix(bg, p.accent, 0.18) } else if hot { crate::mix(bg, p.text, 0.07) } else { bg };
        draw_card_border(dc, trc, fill_c, if on { p.accent } else { card_edge }, 1, crate::sc(6));
        SelectObject(dc, f_btn);
        crate::text(dc, cat.label(), trc, if on { p.accent } else if hot { p.text } else { p.dim }, DT_CENTER);
    }

    HIST.with_borrow(|all| {
        if !all.is_empty() {
            let clr_rc = clear_btn_rect();
            let has_unkept = all.iter().any(|e| !e.kept());
            let clr_label = winrust_common::t!("Очистить всё", "Clear all", ar: "مسح الكل", ja: "すべてクリア", pt: "Limpar tudo", zh: "全部清除", es: "Borrar todo", de: "Alle löschen", fr: "Tout effacer", tr: "Hepsini temizle", tw: "全部清除", uk: "Очистити все");
            let hot = has_unkept && hover == Some(Hit::Clear);
            draw_card_border(dc, clr_rc, if hot { crate::mix(card_bg, p.text, 0.08) } else { card_bg }, card_edge, 1, crate::sc(6));
            SelectObject(dc, f_btn);
            crate::text(dc, clr_label, clr_rc, if has_unkept { p.text } else { p.dim }, DT_CENTER);
        }

        let idxs = classify::filtered_indices(all, &query, active_cat);
        let v: Vec<&Entry> = idxs.iter().map(|&i| &all[i]).collect();
        let (_, panel_h) = content_and_panel_h(&v);
        if v.is_empty() {
            SelectObject(dc, f_glyph_lg);
            crate::text(dc, if !enabled { "\u{E72E}" } else if query.is_empty() { "\u{E77F}" } else { "\u{E721}" }, rc(0, HEAD_H + 22, PANEL_W, HEAD_H + 54), p.dim, DT_CENTER);
            SelectObject(dc, f_title);
            let empty_t = if !enabled {
                winrust_common::t!("История отключена", "History is turned off", tw: "歷史紀錄已停用")
            } else if !query.is_empty() || active_cat != classify::Category::All {
                winrust_common::t!("Ничего не найдено", "Nothing found", tw: "找不到項目")
            } else {
                winrust_common::t!("Буфер обмена пуст", "Nothing here yet", ar: "لا شيء هنا بعد", ja: "履歴は空です", pt: "Nada aqui ainda", zh: "剪贴板为空", es: "El portapapeles está vacío", de: "Zwischenablage ist leer", fr: "Presse-papiers vide", tr: "Pano geçmişi boş", tw: "剪貼簿是空的", uk: "Буфер обміну порожній")
            };
            crate::text(dc, empty_t, rc(PAD_X, HEAD_H + 58, PANEL_W - PAD_X, HEAD_H + 84), p.text, DT_CENTER);
            SelectObject(dc, f_small);
            let empty_s = if !enabled {
                winrust_common::t!("Новые копии не сохраняются", "New copies are not saved", tw: "不會儲存新的複製項目").to_string()
            } else {
                empty_hint(winrust_common::shortcuts::get(winrust_common::shortcuts::Action::BarSnip))
            };
            winrust_common::dwrite::draw_text(dc, &empty_s, rc(PAD_X + 12, HEAD_H + 88, PANEL_W - PAD_X - 12, HEAD_H + 120), p.dim, DT_CENTER | DT_WORDBREAK | DT_NOPREFIX);
            if !enabled {
                let cta = enable_cta_rect();
                draw_card_border(dc, cta, crate::mix(card_bg, p.accent, if hover == Some(Hit::Toggle) { 0.30 } else { 0.18 }), p.accent, 1, crate::sc(7));
                SelectObject(dc, f_btn);
                crate::text(dc, winrust_common::t!("Включить", "Enable", tw: "啟用"), cta, p.accent, DT_CENTER);
            }
            return;
        }

        let view_top = crate::sc(HEAD_H);
        let view_bot = h - crate::sc(FOOT_H);
        let saved = SaveDC(dc);
        IntersectClipRect(dc, 0, view_top, w, view_bot);
        for (i, (top, bottom)) in card_spans(&v).into_iter().enumerate() {
            let (card, rem_rc, pin_rc, lock_rc) = card_rects(top, bottom, scroll);
            if card.bottom <= view_top || card.top >= view_bot { continue; }
            let entry = v[i];
            let vis_sel = crate::anim::hist_sel_visual(sel);
            let sel_w = (1.0 - (i as f32 - vis_sel).abs()).clamp(0.0, 1.0);
            let is_hot = matches!(hover, Some(Hit::Card(j) | Hit::Remove(j) | Hit::Pin(j) | Hit::Protect(j)) if j == i);
            let bg_c = if is_hot { card_hover } else { card_bg };
            let b_col = if sel_w > 0.01 { crate::mix(card_edge, p.accent, sel_w) } else { card_edge };
            let b_px = if i == sel || sel_w > 0.5 { crate::sc(2).max(2) } else { 1 };
            draw_card_border(dc, card, bg_c, b_col, b_px, crate::sc(10));
            let content_r = RECT { left: card.left + crate::sc(12), top: card.top + crate::sc(9), right: lock_rc.left - crate::sc(8), bottom: card.bottom - crate::sc(9) };
            match &entry.content {
                Content::Text(s) => draw_text_card(dc, s, content_r, f_body, f_small, f_glyph, p, card_edge),
                Content::Files(files) => draw_files_card(dc, files, content_r, f_body, f_small, f_glyph, p),
                Content::Image { thumb, w: iw, h: ih, .. } => {
                    draw_dib_preview(dc, thumb, *iw, *ih, RECT { bottom: content_r.bottom - crate::sc(16), ..content_r });
                    SelectObject(dc, f_small);
                    let tag = winrust_common::t!("Изображение", "Image", ar: "صورة", ja: "画像", pt: "Imagem", zh: "图片", es: "Imagen", de: "Bild", fr: "Image", tr: "Görsel", tw: "圖片", uk: "Зображення");
                    crate::text(dc, &format!("{tag} · {iw}×{ih}"), RECT { top: content_r.bottom - crate::sc(15), ..content_r }, p.dim, DT_LEFT);
                }
            }
            let rem_hot = hover == Some(Hit::Remove(i));
            if rem_hot { crate::fill(dc, rem_rc, crate::mix(bg_c, crate::BAD, 0.22), crate::sc(6)); }
            SelectObject(dc, f_glyph);
            crate::text(dc, "\u{E711}", rem_rc, if rem_hot { crate::BAD } else { p.dim }, DT_CENTER);
            let pin_hot = hover == Some(Hit::Pin(i));
            if entry.pinned { crate::fill(dc, pin_rc, crate::mix(bg_c, p.accent, if pin_hot { 0.28 } else { 0.16 }), crate::sc(6)); }
            else if pin_hot { crate::fill(dc, pin_rc, crate::mix(bg_c, p.text, 0.10), crate::sc(6)); }
            crate::text(dc, if entry.pinned { "\u{E840}" } else { "\u{E718}" }, pin_rc, if entry.pinned { p.accent } else if pin_hot { p.text } else { p.dim }, DT_CENTER);
            let lock_hot = hover == Some(Hit::Protect(i));
            if entry.protected || lock_hot { crate::fill(dc, lock_rc, crate::mix(bg_c, p.accent, if lock_hot { 0.28 } else { 0.16 }), crate::sc(6)); }
            crate::text(dc, if entry.protected { "\u{E72E}" } else { "\u{E785}" }, lock_rc, if entry.protected { p.accent } else { p.dim }, DT_CENTER);
        }
        let ms = max_scroll(&v, panel_h);
        if ms > 0 {
            let (content_h, _) = content_and_panel_h(&v);
            let track_t = view_top + crate::sc(4);
            let track_h = (view_bot - track_t - crate::sc(4)).max(1);
            let thumb_h = ((track_h as f32 * (panel_h - HEAD_H - FOOT_H) as f32 / content_h.max(1) as f32) as i32).clamp(crate::sc(24), track_h);
            let thumb_y = track_t + ((track_h - thumb_h) as f32 * (scroll as f32 / ms as f32)) as i32;
            crate::fill(dc, RECT { left: w - crate::sc(6), top: thumb_y, right: w - crate::sc(3), bottom: thumb_y + thumb_h }, crate::mix(bg, p.dim, 0.55), crate::sc(3));
        }
        RestoreDC(dc, saved);
    });

    SelectObject(dc, f_small);
    let foot_rc = rc(PAD_X, 0, PANEL_W - PAD_X, 0);
    crate::text(dc, winrust_common::t!("Enter вставка · Ctrl+Enter копия · Ctrl+P закреп · Ctrl+Tab вкладка", "Enter paste · Ctrl+Enter copy · Ctrl+P pin · Ctrl+Tab tab", tw: "Enter 貼上 · Ctrl+Enter 複製 · Ctrl+P 釘選 · Ctrl+Tab 分頁"), RECT { top: h - crate::sc(FOOT_H), bottom: h - crate::sc(2), ..foot_rc }, p.dim, DT_CENTER | DT_END_ELLIPSIS);
    winrust_common::dwrite::finish_text_frame();
    BitBlt(wdc, 0, 0, w, h, dc, 0, 0, SRCCOPY);
    for f in [f_title, f_body, f_small, f_btn, f_glyph, f_glyph_lg] { DeleteObject(f as _); }
    SelectObject(dc, old_bmp);
    DeleteObject(bmp);
    DeleteDC(dc);
    EndPaint(hw, &ps);
}

