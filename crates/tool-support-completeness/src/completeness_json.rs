//! `completeness_json`: an answer's completeness as its JSON object.

use serde_json::{json, Value};

use crate::{Completeness, ReasonKind};

/// `{"complete": <bool>, "reasons": [{"kind": "<kind>", "detail": "<words>"}], "dataFiles": <n>}`, keys in that
/// order and reasons in rule 46's order, stable within a kind (SPEC-ting-server rule 45). `dataFiles` is the sum of
/// the `DataFiles` counts, which `reasons` leaves out, and is left out itself when 0 (rule 46).
pub fn completeness_json(c: &Completeness) -> Value {
    let (data, mut reasons): (Vec<_>, Vec<_>) =
        c.reasons.iter().partition(|reason| reason.kind == ReasonKind::DataFiles);
    reasons.sort_by_key(|reason| reason.kind);
    let reasons: Vec<Value> =
        reasons.iter().map(|reason| json!({"kind": reason.kind.as_str(), "detail": reason.detail})).collect();
    let mut object = json!({"complete": c.is_complete(), "reasons": reasons});
    let data_files: usize = data.iter().filter_map(|reason| reason.detail.parse::<usize>().ok()).sum();
    if data_files > 0 {
        object["dataFiles"] = json!(data_files);
    }
    object
}
