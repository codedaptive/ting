use crate::hide_base_reference;
use crate::parked_base_references;
use persistence_kit::RowStore;
use persistence_kit::TypedValue;
use shared::UnresolvedReference;
use std::collections::HashMap;
use std::collections::HashSet;
use store_kit::StoreError;
use store_parking::parked_values;
use store_shadow::visible_base_references;
use store_shadow::ShadowedReads;
use store_shadow::Stack;
use store_graph_adapter::native::OverlayBase;
use store_types::ReferenceKey;
use store_types::StoreBatch;
use store_writes::reference_values;

/// The paths of `batch`'s `files` rows over `base`, split as `(content, stat)`, one entry per row in batch order. A
/// row is content when the batch has nodes at its path, or its `content_hash` differs from `base.file_by_path`'s
/// record there, or the base has no record there; any other row is a stat record. A path with several rows can be in
/// both lists.
pub fn content_paths<'a>(
    base: &dyn OverlayBase,
    batch: &StoreBatch<'a>,
) -> Result<(Vec<&'a str>, Vec<&'a str>), StoreError> {
    let noded: HashSet<&str> = batch.nodes.iter().map(|node| node.file_path.as_str()).collect();
    let (mut content, mut stat) = (Vec::new(), Vec::new());
    for file in batch.files {
        let same = base.file_by_path(&file.path)?.is_some_and(|held| held.content_hash == file.content_hash);
        if same && !noded.contains(file.path.as_str()) {
            stat.push(file.path.as_str());
        } else {
            content.push(file.path.as_str());
        }
    }
    Ok((content, stat))
}

/// On `rows` (the caller's overlay transaction), copy each of `keys`' visible base rows (`visible_base_references`,
/// in the base's order) into the overlay and hide the key (`copy_base_references`): a copy is parked when the base
/// row is failed (its id is among `base.failed_references_from_nodes` of the key's node and kind) and pending
/// otherwise, so the merged view shows the same rows, now held by the overlay. Every identical sibling gets its own
/// copy, recording its ordinal in the key's group, so each copy answers under its own base row's id; a later write to
/// one copy, deleting it included, leaves the others answering as they did (fork #1269). `keys` must not repeat a key:
/// `shadow` is what the overlay hid before the copy, so a repeat would copy the group again. Returns the rows copied.
pub(crate) fn copy_base_key_groups(
    rows: &dyn RowStore,
    base: &dyn OverlayBase,
    shadow: &ShadowedReads,
    keys: &[ReferenceKey],
) -> Result<usize, StoreError> {
    let mut copied = 0;
    for key in keys {
        let visible = visible_base_references(base, shadow, key)?;
        let failed: HashSet<i64> = base
            .failed_references_from_nodes(&[key.from_node_id.as_str()], &[key.reference_kind])?
            .into_iter()
            .filter_map(|reference| reference.row_id)
            .collect();
        copied +=
            copy_base_references(rows, &visible, |reference| reference.row_id.is_some_and(|id| failed.contains(&id)))?;
    }
    Ok(copied)
}

/// On `rows` (the caller's overlay transaction), write each of `references` (base rows) into the overlay's
/// `unresolved_refs`, parked when `parked` says so (`parked_values`, as `park_references_by_key` writes them) and
/// pending otherwise, and hide its key in the base (`hide_base_reference`). Each copy records its `copy_ordinal`: its
/// index among the rows of its key in `references`, which `in_place_pairs` reads as the index of the base row it
/// answers for. So `references` must hold every visible base row of each key it names, each key's rows in the base's
/// `references_from` order: a key hides every base row of it, so a row left out disappears, and a row out of order
/// answers in another's place. Returns the rows written.
pub fn copy_base_references(
    rows: &dyn RowStore,
    references: &[UnresolvedReference],
    parked: impl Fn(&UnresolvedReference) -> bool,
) -> Result<usize, StoreError> {
    let mut ordinals: HashMap<ReferenceKey, i64> = HashMap::new();
    for reference in references {
        let key = ReferenceKey::from(reference);
        let ordinal = ordinals.entry(key.clone()).or_insert(0);
        let mut values = reference_values(reference)?;
        if parked(reference) {
            values.extend(parked_values(&reference.reference_name, reference.reference_kind));
        }
        values.insert("copy_ordinal".to_string(), TypedValue::Int(*ordinal));
        *ordinal += 1;
        rows.insert("unresolved_refs", values).map_err(StoreError::Kit)?;
        hide_base_reference(rows, &key)?;
    }
    Ok(references.len())
}

/// Copy into the overlay, in one overlay transaction, every visible base row of each key a visible parked base
/// reference `wanted` accepts has (`copy_base_references`): parked rows stay parked and a pending duplicate of
/// the key stays pending, so the merged view's rows are unchanged, only now held by the overlay. A requeue then
/// runs as the overlay's own write and sees every parked row of the merged view it may reopen. `wanted` may
/// accept more than the requeue reopens. Copies are written in base row id order. Nothing to copy writes nothing.
pub fn copy_parked_base_references(
    layer: &Stack,
    wanted: impl Fn(&UnresolvedReference) -> bool,
) -> Result<(), StoreError> {
    let shadow = layer.write_shadow()?;
    let parked: Vec<UnresolvedReference> =
        parked_base_references(&*layer.base, &shadow)?.into_iter().filter(|reference| wanted(reference)).collect();
    let parked_ids: HashSet<i64> = parked.iter().filter_map(|reference| reference.row_id).collect();
    let keys: HashSet<ReferenceKey> = parked.iter().map(ReferenceKey::from).collect();
    let mut copies = Vec::new();
    for key in &keys {
        copies.extend(visible_base_references(&*layer.base, &shadow, key)?);
    }
    if copies.is_empty() {
        return Ok(());
    }
    copies.sort_by_key(|reference| reference.row_id);
    store_handle::database(&layer.overlay).write_transaction(|rows| {
        copy_base_references(rows, &copies, |reference| reference.row_id.is_some_and(|id| parked_ids.contains(&id)))
    })?;
    Ok(())
}
