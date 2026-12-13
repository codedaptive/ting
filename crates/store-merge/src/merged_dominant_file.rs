use crate::merged_by_edge_key;
use shared::Edge;
use shared::FileRecord;
use std::collections::BTreeSet;
use std::collections::HashMap;
use store_explore::is_low_value_file;
use store_kit::StoreError;
use store_shadow::encode;
use store_shadow::ShadowedReads;
use store_shadow::Stack;
use graph_api::backend::LayeredRowIds;
use store_types::DominantFileResult;

/// Catalog rows read per page while mapping node ids to files.
const CATALOG_PAGE: usize = 10_000;

/// Fewer in-file edges than this is not a meaningful core (`compute_dominant_file`'s floor).
const EDGE_FLOOR: usize = 20;

/// `Store::dominant_file`'s answer for one index holding the stack's merged rows. A per-file count does not
/// split across layers (an edge counts only when both its endpoints are in one file, and those nodes may come
/// from either layer), so it is computed again here: every merged edge whose endpoints are merged nodes of one
/// file counts for that file; files rank by count descending, then path; the first two that are not low-value
/// (`is_low_value_file`, with `files` giving the generated flags) are kept, and the first must reach 20.
pub fn merged_dominant_file(
    layer: &Stack,
    shadow: &ShadowedReads,
    files: &[FileRecord],
) -> Result<Option<DominantFileResult>, StoreError> {
    let paths = merged_node_paths(layer, shadow)?;
    let edges = merged_edges(shadow, layer.base.edges_of_kind(&[])?, layer.overlay.edges_of_kind(&[])?);
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for edge in &edges {
        if let (Some(source), Some(target)) = (paths.get(&edge.source), paths.get(&edge.target)) {
            if source == target {
                *counts.entry(source.as_str()).or_insert(0) += 1;
            }
        }
    }
    let mut ranked: Vec<_> = counts.into_iter().collect();
    ranked.sort_unstable_by(|(left, a), (right, b)| b.cmp(a).then_with(|| left.cmp(right)));
    let generated: BTreeSet<String> =
        files.iter().filter(|file| file.generated == Some(true)).map(|file| file.path.clone()).collect();
    let mut kept = ranked.into_iter().filter(|(path, _)| !is_low_value_file(path, &generated));
    let Some((path, edge_count)) = kept.next().filter(|(_, count)| *count >= EDGE_FLOOR) else {
        return Ok(None);
    };
    Ok(Some(DominantFileResult {
        file_path: path.to_string(),
        edge_count,
        next_edge_count: kept.next().map_or(0, |(_, count)| count),
    }))
}

/// Each merged node's file, by node id, read from the merged catalog page by page.
fn merged_node_paths(layer: &Stack, shadow: &ShadowedReads) -> Result<HashMap<String, String>, StoreError> {
    let mut paths = HashMap::new();
    let mut after = 0;
    loop {
        let page = crate::merged_catalog_after(layer, shadow, after, CATALOG_PAGE)?;
        let Some(last) = page.last() else { return Ok(paths) };
        after = last.row_id;
        paths.extend(page.into_iter().map(|row| (row.id, row.file_path)));
    }
}

/// The base's `base` edges `shadow` does not hide, then the overlay's `overlay` edges whose key is not among them
/// (`merged_by_edge_key`): an edge both layers hold answers once, as the base's. `base` and `overlay` must be the same
/// read of each layer. Each layer's order is kept; the caller orders the whole.
pub fn merged_edges(shadow: &ShadowedReads, base: Vec<Edge>, overlay: Vec<Edge>) -> Vec<Edge> {
    merged_by_edge_key(shadow, base, overlay, |edge| edge)
}

/// `merged_edges`' rule over edges with row ids (`merged_by_edge_key`): the `base` edges `shadow` does not hide, with
/// their ids unchanged, then the `overlay` edges whose key no visible base edge has, each overlay row id `local` turned
/// into the layer's id `encode(depth, local)`. `depth` is the overlay's depth; `base` holds ids in the base's own
/// layered space and `overlay` the overlay file's row ids. `base` and `overlay` must be the same read of each layer,
/// so a shared key is in both answers. Each layer's order is kept.
pub fn merged_edges_with_ids(
    shadow: &ShadowedReads,
    depth: u32,
    base: Vec<(i64, Edge)>,
    overlay: Vec<(i64, Edge)>,
) -> Vec<(i64, Edge)> {
    let overlay = overlay.into_iter().map(|(local, edge)| (encode(depth, local), edge)).collect();
    merged_by_edge_key(shadow, base, overlay, |(_, edge)| edge)
}

/// `(layered row id, node id)` for each node of `ids` the stack shows, with the row id `merged_catalog_after` gives it:
/// - a base node `shadow` does not hide keeps the base's id, also when an overlay node replaces it
///   (`ShadowedReads::replaces_node`), as a single index's node write keeps the row id of a stored id;
/// - an overlay node that replaces no base row is `encode(depth, local)`: above every base id, as a single index
///   numbers a node inserted later (one written again after its file was deleted included).
///
/// No pin check: the caller made `shadow` with `shadowed_reads`, which ran it. In no particular order.
pub fn merged_node_row_ids(
    layer: &Stack,
    shadow: &ShadowedReads,
    ids: &[&str],
) -> Result<Vec<(i64, String)>, StoreError> {
    let mut found: HashMap<String, i64> = layer
        .base
        .node_row_ids(ids)?
        .into_iter()
        .filter(|(_, id)| !shadow.hides_node(id))
        .map(|(row_id, id)| (id, row_id))
        .collect();
    for (local, id) in layer.overlay.node_row_ids(ids)? {
        if !(shadow.replaces_node(&id) && found.contains_key(&id)) {
            found.insert(id, encode(layer.depth, local));
        }
    }
    Ok(found.into_iter().map(|(id, row_id)| (row_id, id)).collect())
}
