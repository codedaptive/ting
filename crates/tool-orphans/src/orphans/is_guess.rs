use super::certain_name_match::CERTAIN_NAME_MATCH;
use super::low_confidence::LOW_CONFIDENCE;
use serde_json::{Map, Value};
use shared::EdgeKind;
use tool_support::queries_shared::{is_candidate_edge, is_type_use_edge};

pub fn is_guess(kind: &str, metadata: Option<&Map<String, Value>>, source_path: &str, target_path: &str) -> bool {
    if let Ok(kind) = kind.parse::<EdgeKind>() {
        if kind == EdgeKind::Calls || is_type_use_edge(kind, metadata) {
            return is_candidate_edge(kind, metadata, Some(source_path), Some(target_path));
        }
    }
    let Some(metadata) = metadata else {
        return false;
    };
    let confidence = metadata.get("confidence").and_then(Value::as_f64).filter(|c| c.is_finite());
    match metadata.get("resolvedBy").and_then(Value::as_str) {
        Some("fuzzy") => true,
        Some("exact-match") if confidence.is_some_and(|c| c < CERTAIN_NAME_MATCH) => true,
        _ => confidence.is_some_and(|c| c < LOW_CONFIDENCE),
    }
}
