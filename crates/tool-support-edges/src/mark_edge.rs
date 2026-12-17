//! `mark_edge`: the uncertainty marks of one edge (SPEC rules 49 and 50).

use crate::{edge_confidence, is_candidate_edge, EdgeMarks, SUSPECT_CONFIDENCE_CUTOFF};
use serde_json::{Map, Value};
use shared_model::EdgeKind;

/// The edge's marks, from the two tests suspects uses (rule 50):
/// name-only is `is_candidate_edge`; low-confidence is a confidence strictly below `SUSPECT_CONFIDENCE_CUTOFF`, on
/// any edge kind (a NaN confidence is not low). A file given as `None` counts as a different file, so an
/// `exact-match` call with either file unknown is marked name-only.
pub fn mark_edge(
    kind: EdgeKind,
    metadata: Option<&Map<String, Value>>,
    source_file: Option<&str>,
    target_file: Option<&str>,
) -> EdgeMarks {
    let confidence = edge_confidence(metadata.and_then(|m| m.get("confidence")));
    EdgeMarks {
        name_only: is_candidate_edge(kind, metadata, source_file, target_file),
        low_confidence: confidence < SUSPECT_CONFIDENCE_CUTOFF,
        confidence,
    }
}
