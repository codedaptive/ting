//! `edge_with_provenance`: an edge as the CLI lists it, with its provenance always present.

use serde_json::{json, Value};

use ::shared_model::Edge;

/// The edge's own serialized fields, then `provenance`: its string, or null when unset.
pub fn edge_with_provenance(edge: &Edge) -> Value {
    let mut value = json!(edge);
    if let Value::Object(fields) = &mut value {
        fields.insert("provenance".into(), json!(edge.provenance));
    }
    value
}
