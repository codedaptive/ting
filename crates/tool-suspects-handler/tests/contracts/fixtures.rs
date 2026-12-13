use serde_json::{json, Value};
use shared::{Edge, EdgeKind, Node};
pub(crate) fn node(id: &str, name: &str, kind: &str, language: &str, file: &str, line: u32) -> Node {
    serde_json::from_value(json!({"id": id, "kind": kind, "name": name,
        "qualifiedName": format!("Q::{name}"), "filePath": file, "language": language,
        "startLine": line, "endLine": line, "startColumn": 0, "endColumn": 0, "updatedAt": 0}))
    .unwrap()
}

pub(crate) fn edge(source: &str, target: &str, metadata: Value, line: u32) -> Edge {
    Edge {
        source: source.into(),
        target: target.into(),
        kind: EdgeKind::Calls,
        metadata: metadata.as_object().cloned(),
        line: Some(line),
        column: None,
        provenance: None,
    }
}
