//! Test-only: a writer store in a fresh folder, and small rows to put in it.

use ::shared_model::Edge;
use ::shared_model::EdgeKind;
use ::shared_model::FileRecord;
use ::shared_model::Language;
use ::shared_model::Node;
use ::shared_model::NodeKind;
use ::shared_model::ReferenceKind;
use ::shared_model::UnresolvedReference;
use store_handle::Store;

use shared::test_support::TempDir as TestDir;

/// A writer store at `<fresh folder>/.ccting/ccting.db`. Keep the folder alive as long as the store.
pub(super) fn writer(label: &str) -> (TestDir, Store) {
    let dir = TestDir::new(label);
    let store = Store::open_writer(&dir.join(".ccting/ccting.db")).expect("open a writer");
    (dir, store)
}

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
    Edge { source: source.into(), target: target.into(), kind, metadata: None, line, column: None, provenance: None }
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
        generated: Some(false),
    }
}
