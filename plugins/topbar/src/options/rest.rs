use super::*;

/// Maps legacy Dynamic Island files onto `Opt::IslandRest` when `topbar-island-rest.txt` is absent.
/// `set_opt` deletes files when set to 0, so on real upgrades legacy flags are absent or non-zero:
/// `IslandSlim` (1) folded the island into a thin line at rest, while `IslandKeepOpen` (1) without
/// `IslandSlim` kept it visible instead of folding to a line.
pub(super) fn resolve_island_rest(rest: Option<u32>, slim: Option<u32>, keep_open: Option<u32>) -> u32 {
    if let Some(v) = rest {
        return v;
    }
    if slim.is_some_and(|v| v != 0) {
        return ISLAND_REST_LINE;
    }
    if keep_open.is_some_and(|v| v != 0) {
        return ISLAND_REST_PILL;
    }
    ISLAND_REST_LINE
}
