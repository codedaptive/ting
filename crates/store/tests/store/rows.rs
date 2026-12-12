//! Rows for the integration tests and, loaded by path, the validation measurements: nodes, edges, references and
//! file records with predictable values.

use ::shared::Edge;
use ::shared::EdgeKind;
use ::shared::FileRecord;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::shared::ReferenceKind;
use ::shared::UnresolvedReference;

/// A method node `id` named `name` in `file` at `line`.
pub fn node(id: &str, name: &str, file: &str, line: u32) -> Node {
    Node {
        id: id.into(),
        kind: NodeKind::Method,
        name: name.into(),
        qualified_name: format!("{file}::{name}"),
        file_path: file.into(),
        language: Language::Rust,
        start_line: line,
        end_line: line + 3,
        start_column: 4,
        end_column: 5,
        docstring: Some("docs".into()),
        signature: Some(format!("fn {name}()")),
        visibility: None,
        is_exported: Some(true),
        is_async: Some(false),
        is_static: Some(false),
        is_abstract: Some(false),
        decorators: Some(vec!["#[inline]".into()]),
        type_parameters: None,
        return_type: None,
        updated_at: 1_700_000_000_000,
    }
}

/// A node from `node` at line 1 whose qualified name is `name`, docstring `common` and signature none, so its
/// search terms are its id, its name and `common`.
pub fn search_node(id: &str, name: &str, path: &str) -> Node {
    let mut row = node(id, name, path, 1);
    row.qualified_name = name.into();
    row.docstring = Some("common".into());
    row.signature = None;
    row
}

/// A `calls` edge from `source` to `target` at `line`.
pub fn call(source: &str, target: &str, line: Option<u32>) -> Edge {
    Edge {
        source: source.into(),
        target: target.into(),
        kind: EdgeKind::Calls,
        metadata: None,
        line,
        column: line.map(|_| 8),
        provenance: None,
    }
}

/// A pending `calls` reference from `from` to `name` in `file`.
pub fn reference(from: &str, name: &str, file: &str) -> UnresolvedReference {
    UnresolvedReference {
        from_node_id: from.into(),
        reference_name: name.into(),
        reference_kind: ReferenceKind::Edge(EdgeKind::Calls),
        line: 3,
        column: 1,
        file_path: Some(file.into()),
        language: Some(Language::Rust),
        candidates: Some(vec!["x".into()]),
        row_id: None,
        type_line: None,
        type_column: None,
    }
}

/// The record of `path` with hash `hash`.
pub fn file(path: &str, hash: &str) -> FileRecord {
    FileRecord {
        path: path.into(),
        content_hash: hash.into(),
        language: Language::Rust,
        size: 100,
        modified_at: 5,
        indexed_at: 6,
        node_count: 2,
        errors: None,
        generated: Some(false),
    }
}
