use crate::kept_target_names;
use persistence_kit::Column;
use persistence_kit::StoragePredicate;
use persistence_kit::TypedValue;
use shared_model::Edge;
use shared_model::Language;
use shared_model::UnresolvedReference;
use std::collections::BTreeMap;
use std::collections::HashMap;
use store_connection::Database;
use store_kit::StoreError;
use store_query::ascending;
use store_query::prerequisite_kinds_term;
use store_query::query_mapped;
use store_query::text_eq;
use store_row::unresolved_reference_from_row;
use store_types::ResolutionEdge;

/// The most file names one query binds: the fork's chunk size (`src/db/queries.ts:48`), the one its
/// `getUnresolvedReferencesByFiles` chunks file paths by.
const FILE_CHUNK: usize = 500;

/// `pending_references_in_files_after`: the next batch of pending references in a set of files.
pub fn pending_references_in_files_after(
    db: &Database,
    files: &[String],
    after: i64,
    limit: usize,
    prerequisites: Option<bool>,
) -> Result<Vec<UnresolvedReference>, StoreError> {
    if files.is_empty() {
        return Ok(Vec::new());
    }
    let mut unique: Vec<&str> = files.iter().map(String::as_str).collect();
    unique.sort_unstable();
    unique.dedup();
    let order = ascending("unresolved_refs", &["id"]);
    let rows = db.rows();
    let rows = rows.as_ref();
    let mut found = Vec::new();
    for chunk in unique.chunks(FILE_CHUNK) {
        let paths = chunk.iter().map(|f| TypedValue::Text(f.to_string())).collect();
        let mut terms = vec![
            text_eq("unresolved_refs", "status", "pending"),
            StoragePredicate::In(Column::new("unresolved_refs", "file_path"), paths),
            StoragePredicate::Gt(Column::new("unresolved_refs", "id"), TypedValue::Int(after)),
        ];
        terms.extend(prerequisite_kinds_term(prerequisites));
        let predicate = StoragePredicate::And(terms);
        found.extend(query_mapped(
            rows,
            "unresolved_refs",
            Some(&predicate),
            &order,
            Some(limit),
            unresolved_reference_from_row,
        )?);
    }
    // Each chunk is in id order on its own; merging them keeps the keyset order across chunks.
    found.sort_by_key(|r| r.row_id);
    found.truncate(limit);
    Ok(found)
}

/// The edges into nodes named `names`, each `(edge id, edge)` of `edges` with its target in `targets` (target id ->
/// (name, position)), kept, paired and ordered as `resolution_edges_by_target_name` answers:
/// - each name counts its edges up to `counted_up_to_edge_id` (all of them without one), and the names
///   `kept_target_names` keeps under `per_name_ceiling` stay; the other names' edges go;
/// - each kept edge is paired with its source node's (file, language) from `sources`, which is asked once with the
///   kept edges; an edge whose source has no entry is dropped;
/// - order: the name's rank in the kept names, then the target's position, then edge kind (byte-wise), then edge id.
pub fn ranked_resolution_edges(
    names: &[&str],
    per_name_ceiling: usize,
    counted_up_to_edge_id: Option<i64>,
    targets: &HashMap<String, (String, i64)>,
    mut edges: Vec<(i64, Edge)>,
    sources: impl FnOnce(&[(i64, Edge)]) -> Result<HashMap<String, (String, Language)>, StoreError>,
) -> Result<Vec<ResolutionEdge>, StoreError> {
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for (id, edge) in &edges {
        if counted_up_to_edge_id.map_or(true, |last| *id <= last) {
            *counts.entry(targets[&edge.target].0.as_str()).or_default() += 1;
        }
    }
    let rank: HashMap<String, usize> = kept_target_names(names, &counts, per_name_ceiling)
        .into_iter()
        .enumerate()
        .map(|(position, name)| (name, position))
        .collect();
    edges.retain(|(_, edge)| rank.contains_key(&targets[&edge.target].0));
    let sources = sources(&edges)?;
    let mut found: Vec<ResolutionEdge> = edges
        .into_iter()
        .filter_map(|(edge_id, edge)| {
            let (file, language) = sources.get(&edge.source)?.clone();
            Some(ResolutionEdge { edge_id, edge, source_file_path: file, source_language: language })
        })
        .collect();
    found.sort_by_cached_key(|e| {
        let (name, position) = &targets[&e.edge.target];
        (rank[name], *position, e.edge.kind.as_str(), e.edge_id)
    });
    Ok(found)
}
