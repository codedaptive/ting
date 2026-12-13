//! Node, edge and file fixtures shared by graph integration targets. Each target uses a subset.
#![allow(dead_code)]

use ::shared::Edge;
use ::shared::EdgeKind;
use ::shared::FileRecord;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

/// A node with default flags; `start_line` is the only position a test sets.
pub(crate) fn node(
    id: &str,
    kind: NodeKind,
    name: &str,
    qualified_name: &str,
    file_path: &str,
    language: Language,
    start_line: u32,
) -> Node {
    Node {
        id: id.into(),
        kind,
        name: name.into(),
        qualified_name: qualified_name.into(),
        file_path: file_path.into(),
        language,
        start_line,
        end_line: start_line + 10,
        start_column: 0,
        end_column: 0,
        docstring: None,
        signature: None,
        visibility: None,
        is_exported: None,
        is_async: None,
        is_static: None,
        is_abstract: None,
        decorators: None,
        type_parameters: None,
        return_type: None,
        updated_at: 0,
    }
}

/// The fork's `tNode`: name and qualified name are the id, the file `src/<id>.ts`, line 1.
pub(crate) fn t_node(id: &str, kind: NodeKind) -> Node {
    node(id, kind, id, id, &format!("src/{id}.ts"), Language::Typescript, 1)
}

/// An edge with no metadata, column or provenance.
pub(crate) fn edge(source: &str, target: &str, kind: EdgeKind, line: Option<u32>) -> Edge {
    Edge { source: source.into(), target: target.into(), kind, metadata: None, line, column: None, provenance: None }
}

/// A tracked file in `language`.
pub(crate) fn file(path: &str, language: Language) -> FileRecord {
    FileRecord {
        path: path.into(),
        content_hash: String::new(),
        language,
        size: 0,
        modified_at: 0,
        indexed_at: 0,
        node_count: 0,
        errors: None,
        generated: None,
    }
}
