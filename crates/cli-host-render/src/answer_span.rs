//! `answer_span`: a `<start>-<end>` range read from two keys of a Xiu answer's JSON object.

use serde_json::Value;

/// `<start>-<end>` from the unsigned integers at `start` and `end` of `object`, or None without both.
pub(super) fn answer_span(object: &Value, start: &str, end: &str) -> Option<String> {
    Some(format!("{}-{}", object[start].as_u64()?, object[end].as_u64()?))
}
