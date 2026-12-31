use serde_json::Value;

use super::super::freshness::split_raw;
use super::super::stdout_json;

pub fn answer_value(raw: &str) -> Value {
    stdout_json(&split_raw(raw).stdout).unwrap_or_default()
}
