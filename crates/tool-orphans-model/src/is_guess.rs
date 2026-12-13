//! `is_guess`: the guess rule for one incoming edge (fork orphans.ts `isGuess`).

use serde_json::{Map, Value};
use shared::EdgeKind;
use tool_support::queries_shared::is_candidate_edge;

/// True when an edge of `kind` carrying `metadata` is a guess. A `calls` edge is a guess exactly when tool-support's
/// `is_candidate_edge` holds for it, given the caller's file `source_path` and the edge's own target's file
/// `target_path` (a same-file exact match is certain). Any other kind, including one that does not parse, takes
/// orphans' own confidence rule: `resolvedBy` is `fuzzy`; or `exact-match` with a numeric confidence below
/// `CERTAIN_NAME_MATCH`; or any numeric confidence below `LOW_CONFIDENCE`. No metadata is certain.
pub fn is_guess(kind: &str, metadata: Option<&Map<String, Value>>, source_path: &str, target_path: &str) -> bool {
    if matches!(kind.parse::<EdgeKind>(), Ok(EdgeKind::Calls)) {
        return is_candidate_edge(EdgeKind::Calls, metadata, Some(source_path), Some(target_path));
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

/// Below this, a non-call edge is a guess (a call is judged by `is_candidate_edge` instead): 0.7 is the lowest common
/// resolver tier (the single-candidate file-path fallback and the like).
pub const LOW_CONFIDENCE: f64 = 0.7;

/// A non-call `exact-match` edge at or above this is a high-confidence name match, treated as certain; below it is a
/// guess (multi-candidate matches score 0.4 / 0.7). A call is judged by `is_candidate_edge` instead.
pub const CERTAIN_NAME_MATCH: f64 = 0.9;
