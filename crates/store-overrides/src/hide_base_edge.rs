use crate::copy_base_key_groups;
use graph_data::EdgeKey;
use graph_data::ReferenceKey;
use persistence_kit::RowStore;
use persistence_kit::TypedValue;
use shared_model::UnresolvedReference;
use std::collections::BTreeMap;
use std::collections::HashMap;
use std::collections::HashSet;
use store_kit::StoreError;
use store_query::insert_or_ignore;
use store_row::ABSENT_COORDINATE;
use store_shadow::belongs_to_base;
use store_shadow::decode;
use store_shadow::in_place_pairs;
use store_shadow::ShadowedReads;
use store_shadow::Stack;

/// Insert-or-ignore the `edge_overrides` row of `key` on `rows` (the caller's overlay transaction), its columns as
/// the `edges` key stores them (an absent coordinate as `ABSENT_COORDINATE`). Returns whether a row was inserted.
pub fn hide_base_edge(rows: &dyn RowStore, key: &EdgeKey) -> Result<bool, StoreError> {
    let coordinate = |value: Option<u32>| TypedValue::Int(value.map_or(ABSENT_COORDINATE, i64::from));
    let values = BTreeMap::from([
        ("source".to_string(), TypedValue::Text(key.source.clone())),
        ("target".to_string(), TypedValue::Text(key.target.clone())),
        ("kind".to_string(), TypedValue::Text(key.kind.as_str().to_string())),
        ("line".to_string(), coordinate(key.line)),
        ("col".to_string(), coordinate(key.col)),
    ]);
    insert_or_ignore(rows, "edge_overrides", values)
}

/// Insert-or-ignore the `reference_overrides` row of `key` on `rows` (the caller's overlay transaction), its columns
/// as `unresolved_refs` stores them. It hides every base row of the key: identical duplicates go together.
/// Returns whether a row was inserted.
pub fn hide_base_reference(rows: &dyn RowStore, key: &ReferenceKey) -> Result<bool, StoreError> {
    let values = BTreeMap::from([
        ("from_node_id".to_string(), TypedValue::Text(key.from_node_id.clone())),
        ("reference_name".to_string(), TypedValue::Text(key.reference_name.clone())),
        ("reference_kind".to_string(), TypedValue::Text(key.reference_kind.as_str().to_string())),
        ("line".to_string(), TypedValue::Int(i64::from(key.line))),
        ("col".to_string(), TypedValue::Int(i64::from(key.col))),
    ]);
    insert_or_ignore(rows, "reference_overrides", values)
}

/// Each of `ids` (layered reference ids, as `layer`'s merged reads hand them out) that names an overlay row or a base
/// row the merged view shows, mapped to the overlay row id a write acts on, with `shadow` as what the overlay hides
/// (`write_shadow`):
/// - an id an in-place overlay row answers as (`ShadowedReads::in_place_local`) is that overlay row;
/// - an id of `layer`'s own depth is the overlay row `decode(id).1` (whether or not a row has it), unless that row
///   answers in place under a base id;
/// - a base id the merged view shows has its key's whole visible group copied into the overlay on `rows`
///   (`copy_base_key_groups`, once per key), then is that base row's own copy (`in_place_pairs`, by the copy's
///   recorded ordinal); a row the overlay wrote itself with the same key is not a copy and keeps its own id;
/// - any other id is absent, so the write skips it as a single index skips an unknown id.
///
/// `rows` is the caller's overlay write transaction, so the copy and the write commit or roll back together. The
/// copy leaves the merged view's rows as they were; only the write that follows changes them.
pub fn overlay_reference_ids(
    layer: &Stack,
    rows: &dyn RowStore,
    shadow: &ShadowedReads,
    ids: &[i64],
) -> Result<HashMap<i64, i64>, StoreError> {
    let mut locals = HashMap::new();
    let mut wanted = HashSet::new();
    let mut seen = HashSet::new();
    let mut keys = Vec::new();
    for &id in ids {
        if let Some(local) = own_local(layer, shadow, id) {
            locals.insert(id, local);
            continue;
        }
        if !belongs_to_base(layer.depth, id) {
            continue;
        }
        let Some(reference) = layer.base.reference_by_row_id(id)?.filter(|row| !shadow.hides_reference(row)) else {
            continue;
        };
        wanted.insert(id);
        let key = ReferenceKey::from(&reference);
        if seen.insert(key.clone()) {
            keys.push(key);
        }
    }
    copy_base_key_groups(rows, &*layer.base, shadow, &keys)?;
    for key in &keys {
        let pairs = in_place_pairs(rows, &*layer.base, shadow, key)?;
        locals.extend(pairs.into_iter().filter(|(_, base_id)| wanted.contains(base_id)).map(|(local, id)| (id, local)));
    }
    Ok(locals)
}

/// The overlay row `id` already names: the in-place row answering as it, or this layer's own row of that id.
fn own_local(layer: &Stack, shadow: &ShadowedReads, id: i64) -> Option<i64> {
    if let Some(local) = shadow.in_place_local(id) {
        return Some(local);
    }
    let (depth, local) = decode(id);
    let own = !belongs_to_base(layer.depth, id) && depth == layer.depth && !shadow.in_place.contains_key(&local);
    own.then_some(local)
}

/// Each of `references` with its `row_id` replaced by the overlay row id `locals` (layered id -> overlay row id, as
/// `overlay_reference_ids` answers) maps it to, or `None` when it has no row id or `locals` has none for it, so
/// `park_reference_rows` skips it. Order and repeats are kept.
pub fn overlay_references(references: &[UnresolvedReference], locals: &HashMap<i64, i64>) -> Vec<UnresolvedReference> {
    references
        .iter()
        .map(|reference| UnresolvedReference {
            row_id: reference.row_id.and_then(|id| locals.get(&id).copied()),
            ..reference.clone()
        })
        .collect()
}
