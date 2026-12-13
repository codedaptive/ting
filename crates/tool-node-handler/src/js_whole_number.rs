//! `js_whole_number`: the fork's reading of a positive JavaScript number as a whole one.

/// The fork's `n > 0 ? Math.floor(n) : undefined` on a JavaScript number: a number above 0 floored and kept as a
/// JavaScript number (never saturated, so `Infinity` stays `Infinity`); 0, a negative, NaN or no number is `None`.
pub(super) fn js_whole_number(value: Option<f64>) -> Option<f64> {
    value.filter(|n| *n > 0.0).map(f64::floor)
}
