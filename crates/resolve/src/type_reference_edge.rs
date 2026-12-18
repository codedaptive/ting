use serde_json::{json, Map};

use ::resolve_base::types::ResolvedRef;
use ::shared::Edge;
use ::shared::EdgeKind;
use ::shared::Provenance;

pub(crate) fn type_reference_edge(r: &ResolvedRef, type_id: &str, line: u32, column: u32) -> Edge {
    let mut metadata = Map::new();
    metadata.insert("resolvedBy".into(), json!(r.resolved_by.as_str()));
    metadata.insert("confidence".into(), json!(r.confidence));
    metadata.insert("typeQualified".into(), json!(true));
    Edge {
        source: r.original.from_node_id.clone(),
        target: type_id.to_string(),
        kind: EdgeKind::References,
        metadata: Some(metadata),
        line: Some(line),
        column: Some(column),
        provenance: Some(Provenance::Heuristic),
    }
}
