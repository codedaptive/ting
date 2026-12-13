use serde_json::{json, Map};

use resolve_base_model::types::UnresolvedRef;
use shared_model::Edge;
use shared_model::EdgeKind;
use shared_model::Provenance;

pub(crate) const TYPE_QUALIFIED_CALL: &str = "type-qualified-call";

pub fn type_reference_edge(r: &UnresolvedRef, type_id: &str) -> Edge {
    let mut metadata = Map::new();
    metadata.insert("resolvedBy".into(), json!(TYPE_QUALIFIED_CALL));
    metadata.insert("confidence".into(), json!(0.8));
    Edge {
        source: r.from_node_id.clone(),
        target: type_id.to_string(),
        kind: EdgeKind::References,
        metadata: Some(metadata),
        line: Some(r.line),
        column: Some(r.column),
        provenance: Some(Provenance::Heuristic),
    }
}
