use super::*;

/// Tooltip text of a bar element ("" = none).
pub(in super::super) unsafe fn tip_text(h: i32) -> String {
    match h {
        TOOLS => tr!("topbar.tools").into(),
        SEARCH => tr!("topbar.search_2").into(),
        TRASH => tr!("topbar.recycle_bin").into(),
        TASKVIEW => tr!("topbar.task_view").into(),
        BELL => tr!("topbar.notifications_2").into(),
        POW_R | POW_S | POW_H => crate::power_name(h).into(),
        KEYB => tr!("topbar.touch_keyboard").into(),
        0 => t!("Пуск", "Start", ar: "ابدأ", ja: "スタート", pt: "Iniciar", de: "Start", fr: "Démarrer", tr: "Başlat", ko: "시작", tw: "開始", zh: "开始", es: "Iniciar", uk: "Пуск", pl: "Start").into(),
        TAPP => t!("Скрытые значки", "Hidden icons", ar: "الأيقونات المخفية", ja: "隠れているアイコン", pt: "Ícones ocultos", de: "Ausgeblendete Symbole", fr: "Icônes cachées", tr: "Gizli simgeler", ko: "숨겨진 아이콘", tw: "隱藏的圖示", zh: "隐藏的图标", es: "Iconos ocultos", uk: "Приховані значки", pl: "Ukryte ikony").into(),
        GEAR if crate::winrust_settings().is_some() => tr!("topbar.winrust_settings").into(),
        GEAR => tr!("topbar.bar_settings").into(),
        SHOWDESK => tr!("topbar.show_desktop").into(),
        CLOCK => {
            let mut t: SYSTEMTIME = zeroed();
            GetLocalTime(&mut t);
            let mut b = [0u16; 80];
            let n = GetDateFormatW(0x0400, 2, &t, null(), b.as_mut_ptr(), 80).max(1) as usize - 1; // DATE_LONGDATE
            String::from_utf16_lossy(&b[..n])
        }
        LANG => trf!("topbar.input_language_2", current_name()),
        WIFI_I => match net() {
            Link::Wifi(q) => trf!("topbar.wi_fi_signal", q = q),
            Link::NoInternet(_) => tr!("topbar.wi_fi_connected_no_internet").into(),
            Link::Cable => tr!("topbar.internet_over_a_cable").into(),
            Link::Offline => tr!("topbar.not_connected_2").into(),
        },
        CPU_METER => widgets::cpu_tip(),
        VOL_I => vol_tip(),
        DEV_I => {
            let mut s = String::new();
            for d in crate::devbat::list() {
                use std::fmt::Write;
                if !s.is_empty() { s.push_str("  ·  "); }
                let _ = write!(s, "{} {}%", d.name, d.pct);
                if d.charging {
                    s.push_str(" · ");
                    s.push_str(tr!("topbar.charging_2"));
                }
            }
            s
        }
        BAT_I => match BAT.get() {
            (p, ac) if p >= 0 => tf!("Батарея {p}%{}", "Battery {p}%{}", ar: "البطارية {p}%{}", ja: "バッテリー {p}%{}", pt: "Bateria {p}%{}", zh: "电量 {p}%{}", de: "Akku {p} %{}", fr: "Batterie {p}\u{00A0}%{}", tr: "Pil %{p}{}", ko: "배터리 {p}%{}", tw: "電量 {p}%{}", uk: "Батарея {p}%{}", es: "Batería {p}%{}", pl: "Bateria {p}%{}", if ac { t!(" · от сети", " · plugged in", ar: " · موصول بالشاحن", ja: " · 電源接続", pt: " · na tomada", zh: " · 已接通电源", de: " · Netzbetrieb", fr: " · sur secteur", tr: " · fişe takılı", ko: " · 전원 연결됨", tw: " · 已接上電源", uk: " · від мережі", es: " · con corriente", pl: " · podłączono zasilacz") } else { "" }),
            _ => String::new(),
        },
        t if t > TAPP && t < TAPP + 100 => bar_idx().get((t - TAPP - 1) as usize).and_then(|&i| TAPPS.with_borrow(|t| t.get(i).map(|i| i.tip.clone()))).unwrap_or_default(),
        i if i >= 1 => {
            let (wins, pin) = BTNS.with_borrow(|b| b.get(i as usize).map(|b| (b.wins.clone(), b.pin))).unwrap_or_default();
            match wins.first() {
                Some(&w) if wins.len() > 1 => format!("{}  (+{})", win_title(w), wins.len() - 1),
                Some(&w) => win_title(w),
                None => PINS.with_borrow(|pins| pin.and_then(|i| pins.get(i)).map(|p| {
                    if p.file_manager { file_manager::NAME.into() } else {
                        std::path::Path::new(&wstr_of(&p.lnk)).file_stem().unwrap_or_default().to_string_lossy().into()
                    }
                }).unwrap_or_default()),
            }
        }
        _ => String::new(),
    }
}
