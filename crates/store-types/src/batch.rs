use shared_model::{Edge, Language};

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
