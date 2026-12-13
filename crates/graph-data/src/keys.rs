use crate::EdgeKey;
use shared_model::Edge;
use shared_model::FileRecord;
use shared_model::Node;
use shared_model::ReferenceKind;
use shared_model::UnresolvedReference;

impl From<&Edge> for EdgeKey {
    /// The key columns of `edge`; its metadata and provenance are not part of the key.
    fn from(edge: &Edge) -> Self {
        EdgeKey {
            source: edge.source.clone(),
            target: edge.target.clone(),
            kind: edge.kind,
            line: edge.line,
            col: edge.column,
        }
    }
}

/// The `unresolved_refs` columns that identify a reference: `(from_node_id, reference_name, reference_kind, line,
/// col)`. The table has no unique constraint on them, so identical duplicate rows can exist, and a key
/// matches every one of them together.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ReferenceKey {
    pub from_node_id: String,
    pub reference_name: String,
    pub reference_kind: ReferenceKind,
    pub line: u32,
    pub col: u32,
}

impl From<&UnresolvedReference> for ReferenceKey {
    /// The key columns of `reference`; its row id, candidates, file path and language are not part of the key.
    fn from(reference: &UnresolvedReference) -> Self {
        ReferenceKey {
            from_node_id: reference.from_node_id.clone(),
            reference_name: reference.reference_name.clone(),
            reference_kind: reference.reference_kind,
            line: reference.line,
            col: reference.column,
        }
    }
}

/// What one `Store::write_batch` writes, normally one file's extraction (the fork's `storeFileBundle`): its nodes,
/// edges, unresolved references and file record. Any part may be empty.
#[derive(Debug, Clone, Copy, Default)]
pub struct StoreBatch<'a> {
    /// Nodes; a node whose id is already stored replaces it.
    pub nodes: &'a [Node],
    /// Edges; an edge already stored (same source, target, kind, line and column) is kept and this one skipped.
    pub edges: &'a [Edge],
    /// Unresolved references, stored as pending; their `row_id` is ignored and assigned by the database.
    pub references: &'a [UnresolvedReference],
    /// File records; a path already stored is replaced.
    pub files: &'a [FileRecord],
}
