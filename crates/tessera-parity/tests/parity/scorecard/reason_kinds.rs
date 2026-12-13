//! The completeness reason kinds an answer names.
use serde_json::Value;

use crate::answer_json::answer_json;

/// The `kind` strings of `completeness.reasons[]` in the answer's top-level JSON object (server spec rule 45), in
/// order; `Some(vec![])` when there are none. None when the answer holds no JSON or no `completeness` object: a
/// text answer gives the reasons in plain words, not kinds.
pub fn reason_kinds(text: &str) -> Option<Vec<String>> {
    let json = answer_json(text)?;
    let completeness = json.get("completeness")?.as_object()?;
    let reasons = completeness.get("reasons").and_then(Value::as_array);
    let kinds = reasons.into_iter().flatten().filter_map(|reason| reason.get("kind")?.as_str());
    Some(kinds.map(String::from).collect())
}
