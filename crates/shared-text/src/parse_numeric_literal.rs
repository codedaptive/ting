/// Parse an unpadded decimal float or unsigned binary, octal or hexadecimal integer.
/// Callers decide which whitespace, non-finite values and default settings to accept.
pub fn parse_numeric_literal(value: &str) -> Option<f64> {
    let radix = match value.get(..2) {
        Some("0x" | "0X") => 16,
        Some("0o" | "0O") => 8,
        Some("0b" | "0B") => 2,
        _ => return value.parse().ok(),
    };
    let digits = &value[2..];
    if digits.is_empty() {
        return None;
    }
    digits
        .chars()
        .try_fold(0.0, |number, digit| digit.to_digit(radix).map(|digit| number * f64::from(radix) + f64::from(digit)))
}
