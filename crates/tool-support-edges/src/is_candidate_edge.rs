use crate::DECLARED_INSTANCE_CONFIDENCE;
use serde_json::{Map, Value};
use shared_model::EdgeKind;

/// Port of suspects.ts `isCandidateEdge`, including SQLite's JSON confidence coercion.
pub fn is_candidate_edge(
    kind: EdgeKind,
    metadata: Option<&Map<String, Value>>,
    source_file: Option<&str>,
    target_file: Option<&str>,
) -> bool {
    if kind != EdgeKind::Calls {
        return false;
    }
    let Some(metadata) = metadata else {
        return false;
    };
    match metadata.get("resolvedBy").and_then(Value::as_str) {
        Some("fuzzy") => true,
        Some("exact-match") => !matches!((source_file, target_file), (Some(a), Some(b)) if a == b),
        Some("instance-method") => {
            let confidence = match metadata.get("confidence") {
                Some(Value::Number(n)) => n.as_f64().unwrap_or(1.0),
                Some(Value::Bool(false)) => 0.0,
                _ => 1.0,
            };
            confidence < DECLARED_INSTANCE_CONFIDENCE
        }
        _ => false,
    }
}
