use serde_json::{json, Value};
use shared_model::{Edge, EdgeKind, Node};
/// A qualified declaration with the supplied location.
pub fn node(id: &str, name: &str, kind: &str, language: &str, file: &str, line: u32) -> Node {
    serde_json::from_value(json!({"id": id, "kind": kind, "name": name,
        "qualifiedName": format!("Q::{name}"), "filePath": file, "language": language,
        "startLine": line, "endLine": line, "startColumn": 0, "endColumn": 0, "updatedAt": 0}))
    .unwrap()
}

/// A call at a specific line with resolver evidence.
pub fn edge(source: &str, target: &str, metadata: Value, line: u32) -> Edge {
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

use shared_model::{FileRecord, Language};

/// A file indexed at one second, with the actual size and hash of the supplied text.
pub fn record(path: &str, language: Language, text: &str, node_count: u32) -> FileRecord {
    FileRecord {
        path: path.into(), language, node_count, size: text.len() as u64,
        content_hash: source_model::hash_content(text),
        modified_at: 1000, indexed_at: 1000, generated: Some(false), errors: None,
    }
}

