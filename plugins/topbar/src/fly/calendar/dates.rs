use super::*;

/// January..December in the UI language; Japanese and Chinese name the month by its number (see `month_title`).
pub(in super::super) fn month_name(m: i32) -> &'static str {
    [
        tr!("topbar.january"),
        tr!("topbar.february"),
        tr!("topbar.march"),
        tr!("topbar.april"),
        tr!("topbar.may"),
        tr!("topbar.june"),
        tr!("topbar.july"),
        tr!("topbar.august"),
        tr!("topbar.september"),
        tr!("topbar.october"),
        tr!("topbar.november"),
        tr!("topbar.december"),
    ][(m.clamp(1, 12) - 1) as usize]
}

/// The calendar header: "Сентябрь 2026", "2026年9月".
pub(in super::super) fn month_title(y: i32, m: i32) -> String {
    match winrust_common::lang!() {
        winrust_common::Lang::Ja | winrust_common::Lang::Zh | winrust_common::Lang::ZhTw => format!("{y}年{m}月"),
        _ => format!("{} {y}", month_name(m)),
    }
}

/// Weekday initials of the calendar's first row, Monday first.
pub(in super::super) fn weekday_initials() -> [&'static str; 7] {
    [
        tr!("topbar.mo"),
        tr!("topbar.tu"),
        tr!("topbar.we"),
        tr!("topbar.th"),
        tr!("topbar.fr"),
        tr!("topbar.sa"),
        tr!("topbar.su"),
    ]
}
