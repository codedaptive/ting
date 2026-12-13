//! Decimal JavaScript `parseInt` for command-line numeric arguments.

use ::search::search::is_js_whitespace;

/// Reads the signed decimal prefix, preserving negative zero and non-finite results.
pub fn js_parse_int(text: &str) -> f64 {
    let text = text.trim_start_matches(is_js_whitespace);
    let digits = text.strip_prefix(['+', '-']).unwrap_or(text);
    let length = digits.bytes().take_while(u8::is_ascii_digit).count();
    if length == 0 {
        return f64::NAN;
    }
    // Parsing the complete digit run rounds once to f64; repeated arithmetic would
    // accumulate rounding errors for integers outside the exact-integer range.
    let magnitude = digits[..length].parse::<f64>().unwrap_or(f64::INFINITY);
    if text.starts_with('-') { -magnitude } else { magnitude }
}
