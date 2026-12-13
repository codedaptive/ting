use super::parse_refused::ParseRefused;
use super::safe_integer::safe_integer;
use serde_json::Value;

/// Sample edges per target: a non-negative safe integer (JSON number or digit string).
pub fn parse_edges(v: &Value) -> Result<u64, ParseRefused> {
    safe_integer(v).ok_or(ParseRefused)
}
