use serde_json::{json, Value};

use super::Completeness;

pub fn completeness_json(c: &Completeness) -> Value {
    let mut reasons: Vec<_> = c.reasons.iter().collect();
    reasons.sort_by_key(|reason| reason.kind);
    let reasons: Vec<Value> = reasons
        .iter()
        .map(|reason| json!({"kind": reason.kind.as_str(), "detail": reason.detail}))
        .collect();
    let mut object = json!({"complete": c.is_complete(), "reasons": reasons});
    if c.data_files > 0 {
        object["dataFiles"] = json!(c.data_files);
    }
    object
}
