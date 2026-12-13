use crate::hide_base_edge;
use crate::tombstone_path;
use persistence_kit::RowStore;
use shared::Edge;
use store_kit::StoreError;
use store_query::text_in_chunks;
use store_shadow::belongs_to_base;
use store_shadow::decode;
use store_shadow::visible_base_edge_keys;
use store_shadow::ShadowedReads;
use store_shadow::Stack;
use graph_api::backend::LayeredRowIds;
use store_graph_adapter::native::OverlayBase;
use store_types::EdgeKey;
use store_writes::delete_edge_rows_by_key;
use store_writes::delete_rows_of_file;

/// On `rows` (the caller's overlay transaction), what a single index's `delete_edge_rows_by_key` does to `keys`, in
/// the order given, over a base of which `shadow` hides what the overlay hides: the overlay's row of each key is
/// deleted, and a key a visible base edge has gets an `edge_overrides` row. Returns the merged edges that went: a
/// key the stack shows counts once (the stack shows one edge per key), an unknown key or a repeat of one already
/// deleted counts nothing.
pub fn delete_merged_edges(
    rows: &dyn RowStore,
    base: &dyn OverlayBase,
    shadow: &ShadowedReads,
    keys: &[EdgeKey],
) -> Result<usize, StoreError> {
    let mut shown = visible_base_edge_keys(base, shadow, keys.iter().map(|key| key.source.as_str()))?;
    let mut removed = 0;
    for key in keys {
        let in_overlay = delete_edge_rows_by_key(rows, std::slice::from_ref(key))? > 0;
        let in_base = shown.remove(key);
        if in_base {
            hide_base_edge(rows, key)?;
        }
        removed += usize::from(in_overlay || in_base);
    }
    Ok(removed)
}

/// On `rows` (the caller's overlay transaction), what a single index's `delete_rows_of_file` does to `path`, over a
/// base of which `shadow` hides what the overlay hides so far. The overlay's own rows of the path go
/// (`delete_rows_of_file`). The base's nodes there whose row the merged view still shows (none at a path `shadow`
/// content-shadows already, `ShadowedReads::hides_content`; a stat path's base nodes are still shown) are hidden by
/// the path's content shadow (its tombstone, or the caller's `shadow_with_paths` when `held`), and with them their
/// edges and references in the base; the overlay's edges from or to those nodes and its references from them are
/// deleted, as the single index's delete removes them. A base node there whose row an
/// overlay node of the same id replaced is left alone: the merged view has that node at the overlay's path, as a
/// single index has it at the path it was last written at. Unless `held` (the batch written next holds a content
/// `files` row for the path, which content-shadows it), a path the base has rows at, or one already shadowed (whose
/// overlay `files` row is gone now), is tombstoned; the tombstone keeps the path content-shadowed even when a
/// same-hash `files` row is written there after it (`stat_paths`). Returns the nodes the merged view had at the
/// path, as the single index's count.
pub fn drop_merged_file(
    rows: &dyn RowStore,
    base: &dyn OverlayBase,
    shadow: &ShadowedReads,
    path: &str,
    held: bool,
) -> Result<usize, StoreError> {
    let shadowed = shadow.hides_path(path);
    let base_ids: Vec<String> = if shadow.hides_content(path) {
        Vec::new()
    } else {
        base.nodes_by_file(path)?.into_iter().map(|node| node.id).filter(|id| !shadow.hides_node_row(id)).collect()
    };
    let ids: Vec<&str> = base_ids.iter().map(String::as_str).collect();
    for (table, column) in [("edges", "source"), ("edges", "target"), ("unresolved_refs", "from_node_id")] {
        for predicate in text_in_chunks(table, column, &ids) {
            rows.delete(table, &predicate).map_err(StoreError::Kit)?;
        }
    }
    let deleted = delete_rows_of_file(rows, path)? + ids.len();
    if !held && (shadowed || !ids.is_empty() || base.file_by_path(path)?.is_some()) {
        tombstone_path(rows, path)?;
    }
    Ok(deleted)
}

/// The edge `layer`'s merged view shows under `id`, with `shadow` as what the overlay hides (`shadowed_reads` for a
/// read, `write_shadow` for a write). A base id is the base's edge of that id while `shadow` does not hide it. An id
/// of `layer`'s own depth is the overlay row `decode(id).1` while no visible base edge has its key: such an edge
/// answers under the base's id (`merged_edges`). Any other id, or a row neither layer shows, is `None`.
pub fn layered_edge_by_id(layer: &Stack, shadow: &ShadowedReads, id: i64) -> Result<Option<Edge>, StoreError> {
    if belongs_to_base(layer.depth, id) {
        return Ok(layer.base.edge_by_row_id(id)?.filter(|edge| !shadow.hides_edge(edge)));
    }
    let (depth, local) = decode(id);
    if depth != layer.depth {
        return Ok(None);
    }
    let Some(edge) = layer.overlay.edge_by_row_id(local)? else { return Ok(None) };
    let visible = visible_base_edge_keys(&*layer.base, shadow, [edge.source.as_str()])?;
    Ok((!visible.contains(&EdgeKey::from(&edge))).then_some(edge))
}

/// The `EdgeKey` of each of `ids` that names an edge `layer`'s merged view shows (`layered_edge_by_id` with
/// `shadow`), in the order given; an id naming none drops out. The merged view shows one edge per key, so the key
/// names exactly the edge the id does, and the key forms (`delete_edges_by_key`,
/// `replace_edges_by_key_with_references`) act on it.
pub fn layered_edge_keys(layer: &Stack, shadow: &ShadowedReads, ids: &[i64]) -> Result<Vec<EdgeKey>, StoreError> {
    let mut keys = Vec::new();
    for &id in ids {
        keys.extend(layered_edge_by_id(layer, shadow, id)?.map(|edge| EdgeKey::from(&edge)));
    }
    Ok(keys)
}
