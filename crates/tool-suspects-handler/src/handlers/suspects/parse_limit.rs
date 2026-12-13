use super::parse_refused::ParseRefused;
use super::safe_integer::safe_integer;
use serde_json::Value;
use tool_support::text::trim_js_whitespace;

/// A target limit: a positive safe integer (JSON number or digit string), or "all" in any case after JS
/// `String.prototype.trim` (U+FEFF goes, U+0085 stays), which means no limit and gives `None`.
pub fn parse_limit(v: &Value) -> Result<Option<u64>, ParseRefused> {
    if let Value::String(s) = v {
        if trim_js_whitespace(s).eq_ignore_ascii_case("all") {
            return Ok(None);
        }
    }
    match safe_integer(v) {
        Some(n) if n > 0 => Ok(Some(n)),
        _ => Err(ParseRefused),
    }
}
