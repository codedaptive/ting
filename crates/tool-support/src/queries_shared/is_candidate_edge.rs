use super::DECLARED_INSTANCE_CONFIDENCE;
use ::shared::EdgeKind;
use serde_json::{Map, Value};

pub fn is_candidate_edge(
    kind: EdgeKind,
    metadata: Option<&Map<String, Value>>,
    source_file: Option<&str>,
    target_file: Option<&str>,
) -> bool {
    if matches!(kind, EdgeKind::Contains | EdgeKind::Exports) {
        return false;
    }
    let Some(metadata) = metadata else {
        return false;
    };
    match metadata.get("resolvedBy").and_then(Value::as_str) {
        Some("fuzzy") => true,
        Some("exact-match") if kind == EdgeKind::Imports => true,
        Some("exact-match" | "function-ref") => {
            !matches!((source_file, target_file), (Some(a), Some(b)) if a == b)
        }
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
