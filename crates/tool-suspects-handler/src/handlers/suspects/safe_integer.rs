use serde_json::Value;
use tool_support::text::trim_js_whitespace;

/// The largest integer a JS number holds exactly (`Number.MAX_SAFE_INTEGER`).
const MAX_SAFE_INTEGER: u64 = (1 << 53) - 1;

/// A non-negative safe integer read from a JSON number or a digit string, as the fork's argument parsers read one.
///
/// A string is trimmed as JS `String.prototype.trim` trims (U+FEFF goes, U+0085 stays) and must then be ASCII
/// digits only; a number must have no fraction (`5.0` is 5). Anything above `MAX_SAFE_INTEGER`, negative, or of
/// another JSON type gives `None`.
pub(super) fn safe_integer(v: &Value) -> Option<u64> {
    let n = match v {
        Value::String(s) => digit_string(trim_js_whitespace(s))?,
        Value::Number(n) => match n.as_u64() {
            Some(u) => u,
            None => whole_float(n.as_f64()?)?,
        },
        _ => return None,
    };
    (n <= MAX_SAFE_INTEGER).then_some(n)
}

/// The value of a non-empty run of ASCII digits; a run too long for u64 is past the safe range anyway.
fn digit_string(s: &str) -> Option<u64> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse().ok()
}

/// A float with no fraction, at least 0 (so -0 is 0) and within the safe range.
fn whole_float(f: f64) -> Option<u64> {
    // The range check comes first, so the conversion never saturates.
    (f >= 0.0 && f.fract() == 0.0 && f <= MAX_SAFE_INTEGER as f64).then(|| f as u64)
}
