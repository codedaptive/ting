use persistence_kit::RowStore;
use persistence_kit::TypedValue;
use shared::UnresolvedReference;
use std::collections::BTreeMap;
use std::collections::HashSet;
use store_kit::StoreError;
use store_query::insert_or_ignore;
use store_shadow::belongs_to_base;
use store_shadow::decode;
use store_shadow::every_reference_kind;
use store_shadow::ShadowedReads;
use store_shadow::Stack;
use graph_api::backend::LayeredRowIds;
use store_graph_adapter::native::OverlayBase;

/// Rows read per page of the base's node catalog and pending references.
const PAGE: usize = 1000;

/// The base's references that `shadow` does not hide and that are parked, each with its row id, in node catalog
/// order. `IndexRead` has no read of parked references, so they are found as every node's references
/// (`node_catalog_after`, then `references_from` of each node) less the pending ones (`pending_references_after`):
/// a whole pass over the base, for the requeues, which act on the merged view. A reference from an id that is not a
/// node is not found.
pub(crate) fn parked_base_references(
    base: &dyn OverlayBase,
    shadow: &ShadowedReads,
) -> Result<Vec<UnresolvedReference>, StoreError> {
    let mut pending = HashSet::new();
    let mut after = 0;
    loop {
        let page = base.pending_references_after(after, PAGE, None)?;
        let Some(last) = page.last().and_then(|reference| reference.row_id) else { break };
        after = last;
        pending.extend(page.into_iter().filter_map(|reference| reference.row_id));
    }
    let kinds = every_reference_kind();
    let mut parked = Vec::new();
    let mut after = 0;
    loop {
        let page = base.node_catalog_after(after, PAGE)?;
        let Some(last) = page.last() else { break };
        after = last.row_id;
        for node in &page {
            parked.extend(base.references_from(&node.id, &kinds)?.into_iter().filter(|reference| {
                !shadow.hides_reference(reference) && !reference.row_id.is_some_and(|id| pending.contains(&id))
            }));
        }
    }
    Ok(parked)
}

/// The reference `layer`'s merged view shows under `id`, as `references_from` numbers it, with `shadow` as what the
/// overlay hides (`shadowed_reads` for a read, `write_shadow` for a write):
/// - an id an in-place overlay row answers as (`ShadowedReads::in_place_local`) is that overlay row;
/// - else a base id is the base's reference of that id while `shadow` does not hide it;
/// - else an id of `layer`'s own depth is the overlay row `decode(id).1`, unless that row answers in place under a
///   base id, so this id names nothing.
///
/// An overlay row answers with `row_id` set to `id`. Any other id, or a row neither layer shows, is `None`.
pub fn layered_reference_by_id(
    layer: &Stack,
    shadow: &ShadowedReads,
    id: i64,
) -> Result<Option<UnresolvedReference>, StoreError> {
    if let Some(local) = shadow.in_place_local(id) {
        return overlay_row(layer, local, id);
    }
    if belongs_to_base(layer.depth, id) {
        return Ok(layer.base.reference_by_row_id(id)?.filter(|reference| !shadow.hides_reference(reference)));
    }
    let (depth, local) = decode(id);
    if depth != layer.depth || shadow.in_place.contains_key(&local) {
        return Ok(None);
    }
    overlay_row(layer, local, id)
}

/// The overlay's row `local`, answered under the layered id `id`.
fn overlay_row(layer: &Stack, local: i64, id: i64) -> Result<Option<UnresolvedReference>, StoreError> {
    Ok(layer.overlay.reference_by_row_id(local)?.map(|reference| UnresolvedReference { row_id: Some(id), ..reference }))
}

/// `shadow` with `content` content-shadowed and `stat` shadowed as stat paths: what the overlay hides once a write in
/// progress has tombstoned those paths or written their `files` rows. A path of `content` it did not content-shadow
/// yet (newly shadowed, or a stat path until now) has its base nodes hidden from then on (a replaced node at one of
/// them is hidden by its path from then on). A path of `stat` it did not shadow yet becomes a stat path, its base
/// content left visible; one it already shadows keeps what it was. A write decides which base rows its later steps
/// see by it, inside one overlay transaction, before the overlay's tables say so.
pub fn shadow_with_paths(
    base: &dyn OverlayBase,
    shadow: &ShadowedReads,
    content: &[&str],
    stat: &[&str],
) -> Result<ShadowedReads, StoreError> {
    let mut shadowed = shadow.paths.clone();
    let mut stat_paths = shadow.stat_paths.clone();
    let mut nodes = shadow.nodes.clone();
    for path in content {
        let was_stat = stat_paths.remove(*path);
        if shadowed.insert((*path).to_string()) || was_stat {
            nodes.extend(base.nodes_by_file(path)?);
        }
    }
    for path in stat {
        if shadowed.insert((*path).to_string()) {
            stat_paths.insert((*path).to_string());
        }
    }
    let wider = ShadowedReads::new(shadowed, nodes, shadow.edge_overrides.clone(), shadow.reference_overrides.clone());
    Ok(wider.with_stat_paths(stat_paths).with_replaced(shadow.replaced.clone()).with_in_place(shadow.in_place.clone()))
}

/// Insert-or-ignore the `path_tombstones` row of `path` on `rows` (the caller's overlay transaction). Returns whether
/// a row was inserted.
pub(crate) fn tombstone_path(rows: &dyn RowStore, path: &str) -> Result<bool, StoreError> {
    let values = BTreeMap::from([("path".to_string(), TypedValue::Text(path.to_string()))]);
    insert_or_ignore(rows, "path_tombstones", values)
}
