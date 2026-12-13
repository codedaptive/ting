//! `answer_word`: one string member of a Xiu answer's JSON object.

use serde_json::Value;

/// The string at `key` of `object`, empty when absent or not a string.
pub(super) fn answer_word<'a>(object: &'a Value, key: &str) -> &'a str {
    object[key].as_str().unwrap_or_default()
}
