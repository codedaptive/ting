//! `implementations_depth`: the `--depth` value (fork 4fdda779 src/bin/codegraph.ts:2923).

use cli_nav_support::js_parse_int;
use ::graph::graph::type_hierarchy::MAX_DESCENDANT_DEPTH;

/// Parses `--depth` as JavaScript's `parseInt`, defaulting to 1 and clamping to 1..=MAX_DESCENDANT_DEPTH.
pub(super) fn implementations_depth(value: Option<&str>) -> u32 {
    let parsed = js_parse_int(value.filter(|text| !text.is_empty()).unwrap_or("1"));
    // The fork's `|| 1`: NaN and zero both fall back to one level.
    let depth = if parsed.is_nan() || parsed == 0.0 { 1.0 } else { parsed };
    // Clamped to 1..=MAX_DESCENDANT_DEPTH first, so the conversion is exact.
    depth.clamp(1.0, f64::from(MAX_DESCENDANT_DEPTH)) as u32
}
