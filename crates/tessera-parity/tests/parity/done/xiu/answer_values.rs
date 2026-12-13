//! The top-level values of an answer whose keys the spec does not fix.
use serde_json::Value;

/// Each value of `answer`'s object, in the object's order; nothing when `answer` is not an object.
pub fn answer_values(answer: &Value) -> impl Iterator<Item = &Value> {
    answer.as_object().into_iter().flat_map(|map| map.values())
}
