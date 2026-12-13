use crate::EdgeKey;
use shared::Edge;
use shared::FileRecord;
use shared::Language;
use shared::Node;
use shared::ReferenceKind;
use shared::UnresolvedReference;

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

/// One importing edge's source context. Several edges may give identical values; `imports_into` keeps them all.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportInto {
    /// The source node's file.
    pub file_path: String,
    /// The source node's language.
    pub language: Language,
    /// The SQL TEXT result of extracting `metadata.refName`: strings are decoded, arrays/objects kept as JSON
    /// text, and absent, null, malformed or numeric/boolean values give `None`, as in the fork's SQL-result check.
    pub ref_name: Option<String>,
}

/// One `edges` row as `Store::resolution_edges_by_target_name` reads it (the fork's `Edge & { edgeId,
/// sourceFilePath, sourceLanguage }`): what a sync needs to turn the edge back into the reference it was resolved
/// from, and to delete it by `edge_id` (`Store::delete_edges_by_id`).
#[derive(Debug, Clone, PartialEq)]
pub struct ResolutionEdge {
    /// The row's `id` (SQLite's row key): positive, unique, higher for an edge stored later. On an overlay write
    /// handle (`LayeredStore::into_store`) it is the layered id the handle's row-id writes take: a base edge keeps its
    /// id, an overlay edge is `encode(depth, local)`.
    pub edge_id: i64,
    /// The edge.
    pub edge: Edge,
    /// The file of the edge's source node.
    pub source_file_path: String,
    /// The language of the edge's source node.
    pub source_language: Language,
}

/// The collection side of BM25 on one layer, net of the files a layer above it holds: `documents` is how many live
/// nodes it has (FTS5's `xRowCount`), `tokens` the sum of their token counts (`xColumnTotalSize(-1)`). Counts, not
/// an average, so layers' totals add up.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SearchTotals {
    /// Live nodes.
    pub documents: u64,
    /// Their tokens, repeats included.
    pub tokens: u64,
}

/// The counts of one synthesis replace.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SynthesisReplaceReport {
    /// Synthesized edges deleted: the whole earlier set.
    pub removed_edges: usize,
    /// New edges stored.
    pub inserted_edges: usize,
    /// New edges not stored because the same edge (source, target, kind, line, column) already was.
    pub duplicate_edges: usize,
    /// `synthesis_inputs` rows written: the distinct input files the index holds as files.
    pub inputs: usize,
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
