use super::*;

/// Distribute available horizontal work-area width evenly across the columns that fit so the right margin
/// matches the left without shrinking cells or changing icon size (#2634).
pub(in super::super) fn desktop_col_spacing(width: i32, desired: i32) -> i32 {
    if width <= 0 || desired <= 0 { return desired; }
    let cols = width / desired;
    if cols <= 1 { return desired; }
    (width / cols).min(desired * 5 / 4)
}

/// Fit one more usable row when the remaining desktop height is nearly a full icon cell;
/// otherwise distribute the slack evenly across the rows that fit so the bottom margin stays balanced.
pub(in super::super) fn desktop_row_spacing(height: i32, desired: i32) -> i32 {
    if height <= 0 || desired <= 0 { return desired; }
    let rows = (height + desired - 1) / desired;
    let fitted = height / rows;
    if fitted * 5 >= desired * 4 {
        return fitted;
    }
    desktop_col_spacing(height, desired)
}

/// Normal labels have two lines. Include the gap below the icon and room for the shadow.
pub(in super::super) fn desktop_row_minimum() -> i32 {
    let icon = desk_metrics::desktop_metrics(desktop_scale()).0;
    ui::sc(icon) + ui::sc(5) + 2 * unsafe { desk_alpha::label_line_height() } + ui::sc(2)
}

pub(in super::super) fn readable_row_spacing(height: i32, desired: i32, minimum: i32) -> i32 {
    let fitted = desktop_row_spacing(height, desired);
    if fitted >= minimum { return fitted; }
    // Drop a row only when fitting the extra row would clip the labels.
    (height / (height / minimum).max(1)).max(minimum)
}
