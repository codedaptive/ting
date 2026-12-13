//! `js_trim_units`: JavaScript's `String.prototype.trim`, on a UTF-16 string.

use super::{is_js_space, js_view};

/// `units` without their leading and trailing JavaScript whitespace (`is_js_space` on each unit's `js_view` byte, so
/// `\r` and the non-ASCII spaces go too).
pub fn js_trim_units(units: &[u16]) -> &[u16] {
    let view = js_view(units);
    let start = view.iter().position(|&b| !is_js_space(b)).unwrap_or(view.len());
    let end = view.iter().rposition(|&b| !is_js_space(b)).map_or(start, |i| i + 1);
    &units[start..end]
}
