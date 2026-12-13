//! `through_names`: the fork's SQL exact-name or first-dotted-prefix predicate over an extracted JSON value.

use std::collections::HashSet;
use store_row::SqlValue;

/// Match `ref_name IN (text names) OR (instr(ref_name, '.') > 1 AND first_part IN (text names))`.
/// Exact matching preserves storage classes; only the instr/substr branch coerces a numeric scalar to text.
pub fn through_names(value: &SqlValue, names: &HashSet<&str>) -> bool {
    match value {
        SqlValue::Text(text) => {
            names.contains(text.as_str())
                || text.find('.').is_some_and(|dot| {
                    // SQLite instr sees embedded NUL, but substr stops there even when the dot occurs after it.
                    dot > 0 && text[..dot].split('\0').next().is_some_and(|prefix| names.contains(prefix))
                })
        }
        SqlValue::Real(number) => real_prefix(*number).is_some_and(|prefix| names.contains(prefix.as_str())),
        // INTEGER and NULL have no dot when instr casts them to text, and text lookup values cannot equal them.
        _ => false,
    }
}

/// The prefix before the dot in SQLite's REAL-to-text cast. Its %!.15g spelling uses scientific notation below
/// exponent -4 or at/above 15, and always includes a decimal point for a finite REAL, even an integral one.
fn real_prefix(number: f64) -> Option<String> {
    if !number.is_finite() {
        return None;
    }
    let number = if number == 0.0 { 0.0 } else { number };
    let scientific = format!("{number:.14e}");
    let (mantissa, exponent) = scientific.split_once('e')?;
    let exponent: i32 = exponent.parse().ok()?;
    if !(-4..15).contains(&exponent) {
        return Some(mantissa.split('.').next()?.to_owned());
    }
    let sign = if number.is_sign_negative() { "-" } else { "" };
    if exponent < 0 {
        return Some(format!("{sign}0"));
    }
    let digits = mantissa.trim_start_matches('-').replace('.', "");
    Some(format!("{sign}{}", &digits[..exponent as usize + 1]))
}
