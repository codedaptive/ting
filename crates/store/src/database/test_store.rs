use ::shared::Edge;
use ::shared::EdgeKind;
use ::shared::FileRecord;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::shared::ReferenceKind;
use ::shared::UnresolvedReference;

/// A function node `id` named `name` in `file` at `line`.
pub(super) fn node(id: &str, name: &str, file: &str, line: u32) -> Node {
    Node {
        id: id.into(),
        kind: NodeKind::Function,
        name: name.into(),
        qualified_name: format!("{file}::{name}"),
        file_path: file.into(),
        language: Language::Typescript,
        start_line: line,
        end_line: line + 2,
        start_column: 0,
        end_column: 1,
        docstring: None,
        signature: None,
        visibility: None,
        is_exported: Some(false),
        is_async: Some(false),
        is_static: Some(false),
        is_abstract: Some(false),
        decorators: None,
        type_parameters: None,
        return_type: None,
        updated_at: 1,
    }
}

/// An edge of `kind` from `source` to `target` at `line` (no column).
pub(super) fn edge(source: &str, target: &str, kind: EdgeKind, line: Option<u32>) -> Edge {
    Edge {
        source: source.into(),
        target: target.into(),
        kind,
        metadata: None,
        line,
        column: None,
        provenance: None,
    }
}

/// A pending call reference from `from` to `name`, in `file`.
pub(super) fn reference(from: &str, name: &str, file: &str) -> UnresolvedReference {
    UnresolvedReference {
        from_node_id: from.into(),
        reference_name: name.into(),
        reference_kind: ReferenceKind::Edge(EdgeKind::Calls),
        line: 1,
        column: 2,
        file_path: Some(file.into()),
        language: Some(Language::Typescript),
        candidates: None,
        row_id: None,
    }
}

/// A file record for `path` with content hash `hash`.
pub(super) fn file(path: &str, hash: &str) -> FileRecord {
    FileRecord {
        path: path.into(),
        content_hash: hash.into(),
        language: Language::Typescript,
        size: 10,
        modified_at: 1,
        indexed_at: 2,
        node_count: 1,
        errors: None,
        test_level: None,
        generated: Some(false),
    }
}
