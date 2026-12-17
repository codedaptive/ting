//! A small Rust project as its index holds it: files containing their symbols, a trait two structs implement and
//! override, calls across files (one call site repeated on two lines, one without a position), an instantiation, a
//! recursive helper, a type reference, an import, and an edge to a node that is not stored.

use ::shared_model::Edge;
use ::shared_model::EdgeKind as E;
use ::shared_model::FileRecord;
use ::shared_model::Language;
use ::shared_model::Node;
use ::shared_model::NodeKind as K;
use ::shared_model::Visibility;

/// A node with its flags as the store reads them back (a flag is stored 1 or 0, so never `None`).
pub fn node(id: &str, kind: K, name: &str, file: &str, line: u32) -> Node {
    Node {
        id: id.into(),
        kind,
        name: name.into(),
        qualified_name: format!("{file}::{name}"),
        file_path: file.into(),
        language: Language::Rust,
        start_line: line,
        end_line: line + 4,
        start_column: 0,
        end_column: 1,
        docstring: None,
        signature: Some(format!("fn {name}()")),
        visibility: Some(Visibility::Public),
        is_exported: Some(true),
        is_async: Some(false),
        is_static: Some(false),
        is_abstract: Some(kind == K::Trait),
        decorators: None,
        type_parameters: None,
        return_type: None,
        updated_at: 1,
    }
}

/// An edge at `line`, column 4 when a line is given.
pub fn edge(source: &str, target: &str, kind: E, line: Option<u32>) -> Edge {
    Edge {
        source: source.into(),
        target: target.into(),
        kind,
        metadata: None,
        line,
        column: line.map(|_| 4),
        provenance: None,
    }
}

/// The record of a Rust file.
pub fn file(path: &str) -> FileRecord {
    FileRecord {
        path: path.into(),
        content_hash: format!("h-{path}"),
        language: Language::Rust,
        size: 10,
        modified_at: 2,
        indexed_at: 3,
        node_count: 1,
        errors: None,
        generated: Some(false),
    }
}
