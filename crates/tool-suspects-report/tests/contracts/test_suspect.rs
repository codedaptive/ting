//! A fixed one-edge `Suspect` for the JSON report tests, with the edge's confidence set by the caller.

use tool_suspects_rank::{Suspect, SuspectEdge, SuspectFlag};

pub(super) fn sample(confidence: f64) -> Suspect {
    Suspect {
        target_id: "t".into(), target_name: "f".into(), target_qualified_name: "T::f".into(),
        target_kind: "method".into(), target_file: "t.rs".into(), target_line: 3,
        language: "rust".into(), flags: vec![SuspectFlag::LowConfidence], definitions: 2,
        score: 1, edge_count: 1,
        edges: vec![SuspectEdge { caller_id: "c".into(), caller_name: "call".into(), caller_file: "c.rs".into(),
            line: None, ref_name: None, resolved_by: "fuzzy".into(), confidence, flags: vec![SuspectFlag::LowConfidence] }],
    }
}
