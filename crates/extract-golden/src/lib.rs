//! Compare extraction records with the checked-in expectations for a source file.

use serde_json::{json, Value};
use shared_model::{ExtractionResult, Node, NodeKind};

/// Compare the four collections as multisets, excluding the runtime stamp on extracted nodes.
pub fn matches(result: &ExtractionResult, expected: &Value) -> bool {
    let Some(object) = expected.as_object().filter(|o| o.len() == 4) else { return false };
    let actual = ordered(result);
    object.iter().all(|(key, rows)| {
        let Some(want) = rows.as_array() else { return false };
        let Some(got) = actual[key].as_array() else { return false };
        if got.len() != want.len() {
            return false;
        }
        let mut remaining = std::collections::HashMap::new();
        for row in want {
            *remaining.entry(row).or_insert(0usize) += 1;
        }
        for row in got {
            let Some(count) = remaining.get_mut(row).filter(|count| **count > 0) else { return false };
            *count -= 1;
        }
        true
    })
}

/// Keep the extractor's emission order and omit wall time and node timestamps.
pub fn ordered(result: &ExtractionResult) -> Value {
    let mut records = json!({
        "nodes": result.nodes,
        "edges": result.edges,
        "unresolvedReferences": result.unresolved_references,
        "errors": result.errors,
    });
    for node in records["nodes"].as_array_mut().unwrap() {
        node.as_object_mut().unwrap().remove("updatedAt");
    }
    records
}

/// Find the first emitted node with both the expected kind and exact name.
pub fn named<'a>(result: &'a ExtractionResult, kind: NodeKind, name: &str) -> Option<&'a Node> {
    result.nodes.iter().find(|n| n.kind == kind && n.name == name)
}
