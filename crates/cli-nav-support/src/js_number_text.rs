//! JavaScript number spellings for CLI numeric diagnostics.

/// Formats a number with JavaScript's special values and decimal/exponent thresholds.
#[allow(dead_code)]
pub fn js_number_text(number: f64) -> String {
    if number.is_nan() {
        return "NaN".to_string();
    }
    if number == 0.0 {
        return "0".to_string();
    }
    if number.is_infinite() {
        return if number.is_sign_negative() { "-Infinity" } else { "Infinity" }.to_string();
    }
    if number.abs() >= 1e21 || number.abs() < 1e-6 {
        let text = format!("{number:e}");
        let (mantissa, exponent) = text.split_once('e').unwrap_or((&text, "0"));
        let sign = if exponent.starts_with('-') { "" } else { "+" };
        return format!("{mantissa}e{sign}{exponent}");
    }
    number.to_string()
}
