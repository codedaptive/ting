use persistence_kit::Column;
use persistence_kit::StoragePredicate;
use persistence_kit::TypedValue;
use shared_model::Node;
use shared_model::UnresolvedReference;
use std::collections::BTreeMap;
use std::collections::HashMap;
use std::collections::HashSet;
use store_connection::Database;
use store_kit::StoreError;
use store_query::ascending;
use store_query::prerequisite_kinds_term;
use store_query::query_mapped;
use store_query::text_eq;
use store_row::unresolved_reference_from_row;

/// `failed_references_named`: the failed references with some name tails, each with its from-node.
pub fn failed_references_named(db: &Database, tails: &[&str]) -> Result<Vec<(UnresolvedReference, Node)>, StoreError> {
    let references = crate::failed_references_by_tail(db, tails)?;
    let from_ids: Vec<&str> = references.iter().map(|r| r.from_node_id.as_str()).collect();
    let nodes: HashMap<String, Node> =
        store_reads::nodes_by_ids(db, &from_ids)?.into_iter().map(|node| (node.id.clone(), node)).collect();
    Ok(references
        .into_iter()
        .filter_map(|reference| {
            let node = nodes.get(&reference.from_node_id)?.clone();
            Some((reference, node))
        })
        .collect())
}

/// `failed_references_with_full_name`: the failed references with some full names, each with its from-node.
pub fn failed_references_with_full_name(
    db: &Database,
    names: &[&str],
) -> Result<Vec<(UnresolvedReference, Node)>, StoreError> {
    let references = crate::failed_references_by_full_name(db, names)?;
    let from_ids: Vec<&str> = references.iter().map(|r| r.from_node_id.as_str()).collect();
    let nodes: HashMap<String, Node> =
        store_reads::nodes_by_ids(db, &from_ids)?.into_iter().map(|node| (node.id.clone(), node)).collect();
    Ok(references
        .into_iter()
        .filter_map(|reference| {
            let node = nodes.get(&reference.from_node_id)?.clone();
            Some((reference, node))
        })
        .collect())
}

/// The fork's `SQLITE_PARAM_CHUNK_SIZE`: `getResolutionEdgesByTargetName` counts and loads names 500 at a time, and
/// that chunking, not a sort, decides the order of its result. Tessera's own reads chunk at `IN_CHUNK`.
const FORK_NAME_CHUNK: usize = 500;

/// The names of `names` (first occurrence kept, repeats dropped) whose `counts` entry exists and is at most
/// `ceiling`, in the order the fork returns their edges. Its pass 1 groups each 500-name chunk of the input by name
/// (so each chunk's kept names come out sorted, and a name with no counted edge has no row and is dropped); its
/// pass 2 reads each 500-name chunk of that kept list through a sorted `IN` list. So: the kept list, re-chunked by
/// 500, each chunk sorted byte-wise. Up to 500 names this is plain byte-wise order.
pub fn kept_target_names(names: &[&str], counts: &BTreeMap<&str, usize>, ceiling: usize) -> Vec<String> {
    let mut seen = HashSet::new();
    let unique: Vec<&str> = names.iter().copied().filter(|n| seen.insert(*n)).collect();
    let mut kept: Vec<&str> = Vec::new();
    for chunk in unique.chunks(FORK_NAME_CHUNK) {
        let mut chunk: Vec<&str> =
            chunk.iter().copied().filter(|name| counts.get(name).is_some_and(|count| *count <= ceiling)).collect();
        chunk.sort_unstable();
        kept.extend(chunk);
    }
    let mut order = Vec::with_capacity(kept.len());
    for chunk in kept.chunks(FORK_NAME_CHUNK) {
        let mut chunk = chunk.to_vec();
        chunk.sort_unstable();
        order.extend(chunk.into_iter().map(str::to_string));
    }
    order
}

/// `pending_references_after`: the next batch of pending references.
pub fn pending_references_after(
    db: &Database,
    after: i64,
    limit: usize,
    prerequisites: Option<bool>,
) -> Result<Vec<UnresolvedReference>, StoreError> {
    let mut terms = vec![
        text_eq("unresolved_refs", "status", "pending"),
        StoragePredicate::Gt(Column::new("unresolved_refs", "id"), TypedValue::Int(after)),
    ];
    terms.extend(prerequisite_kinds_term(prerequisites));
    let predicate = StoragePredicate::And(terms);
    let order = ascending("unresolved_refs", &["id"]);
    let rows = db.rows();
    let rows = rows.as_ref();
    query_mapped(rows, "unresolved_refs", Some(&predicate), &order, Some(limit), unresolved_reference_from_row)
}
