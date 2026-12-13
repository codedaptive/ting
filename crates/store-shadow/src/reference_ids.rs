use crate::ShadowedReads;
use crate::Stack;
use persistence_kit::RowStore;
use shared::EdgeKind;
use shared::ReferenceKind;
use shared::UnresolvedReference;
use std::collections::HashMap;
use store_handle::Store;
use store_kit::StoreError;
use store_query::ascending;
use store_query::query_mapped;
use store_revisions::read_counter;
use store_row::ColumnSource;
use store_row::KitRow;
use store_row::RowError;
use store_row::SqlValue;
use store_schema::BASE_CONTENT_REVISION_KEY;
use store_graph_adapter::native::OverlayBase;
use store_types::ReferenceKey;
use store_writes::reference_key_rows;

impl Stack {
    /// The base content revision stored under `BASE_CONTENT_REVISION_KEY` in the overlay, or `None` when the overlay
    /// has no pin (after `LayeredStore::clear_overlay_removing`). One primary-key read; a stored value that is not a
    /// decimal `u64` is an error (`read_counter`).
    pub fn base_pin(&self) -> Result<Option<u64>, StoreError> {
        read_counter(store_handle::database(&self.overlay).rows().as_ref(), BASE_CONTENT_REVISION_KEY)
    }
}

/// Whether `id`, handed out by the layer at `depth`, names a row of its base rather than of the layer itself.
pub fn belongs_to_base(depth: u32, id: i64) -> bool {
    id < i64::from(depth) << LOCAL_BITS
}

/// `(depth, local)` of an id `encode` made: the layer it came from and its SQLite row id there.
pub fn decode(id: i64) -> (u32, i64) {
    let depth = u32::try_from(id >> LOCAL_BITS).unwrap_or(0);
    (depth, id & ((1 << LOCAL_BITS) - 1))
}

/// The id of the row with SQLite row id `local` in the layer at `depth`: `(depth << 40) | local`. A base row's id
/// passes through unchanged, so every id of a layer at `depth` is at least `depth << 40` and above every id its
/// base hands out.
pub fn encode(depth: u32, local: i64) -> i64 {
    (i64::from(depth) << LOCAL_BITS) | local
}

/// Every `ReferenceKind`: one per edge kind, and `FunctionRef`. `references_from` answers only the kinds it is
/// given, so a read of all of a node's references names them all.
pub fn every_reference_kind() -> Vec<ReferenceKind> {
    EdgeKind::ALL.iter().map(|kind| ReferenceKind::Edge(*kind)).chain([ReferenceKind::FunctionRef]).collect()
}

/// `(overlay row id, base row id)` for each overlay row of `key`, read on `rows` in row id order, that is a copy of a
/// base row (its `copy_ordinal` is set, by `copy_base_references`): the copy answers for the base row at that ordinal among
/// `base`'s rows of `key` in `references_from` order, while `shadow` does not hide that row's node. An overlay row
/// without an ordinal is the overlay's own and keeps its own id; a copy since deleted leaves its base row plainly
/// hidden and the other copies paired as they were. A key the overlay holds no copy of reads nothing from `base`.
/// `rows` is the overlay's connection, or the caller's overlay transaction, whose uncommitted rows it then sees.
pub fn in_place_pairs(
    rows: &dyn RowStore,
    base: &dyn OverlayBase,
    shadow: &ShadowedReads,
    key: &ReferenceKey,
) -> Result<Vec<(i64, i64)>, StoreError> {
    let order = ascending("unresolved_refs", &["id"]);
    let copies: Vec<(i64, usize)> =
        query_mapped(rows, "unresolved_refs", Some(&reference_key_rows(key)), &order, None, copy_of)?
            .into_iter()
            .flatten()
            .collect();
    if copies.is_empty() {
        return Ok(Vec::new());
    }
    let group: Vec<UnresolvedReference> = base
        .references_from(&key.from_node_id, &[key.reference_kind])?
        .into_iter()
        .filter(|reference| ReferenceKey::from(reference) == *key)
        .collect();
    Ok(copies
        .into_iter()
        .filter_map(|(local, ordinal)| {
            let replaced = group.get(ordinal).filter(|row| !shadow.hides_node(&row.from_node_id))?;
            Some((local, replaced.row_id?))
        })
        .collect())
}

/// `(row id, ordinal)` of a copy row, or `None` for a row the overlay wrote itself.
fn copy_of(row: &KitRow) -> Result<Option<(i64, usize)>, RowError> {
    let integer = |column: &str| match row.column(column) {
        Some(SqlValue::Integer(value)) => Some(*value),
        _ => None,
    };
    Ok(integer("id").zip(integer("copy_ordinal").and_then(|ordinal| usize::try_from(ordinal).ok())))
}

/// For each key `shadow` overrides, the overlay's copies of the key's base rows paired with the base rows they were
/// copied from (`in_place_pairs`, by each copy's recorded ordinal): each copy's overlay row id mapped to its base
/// row's id. A single index parks, requeues or deletes a reference in place, keeping its row's id, and the overlay
/// makes such a change on a copy of the base row beside the override, so the stack answers the copy at the base
/// row's position, with the base row's id. Each identical duplicate of a key has its own copy and its own ordinal;
/// an overlay row that is not a copy keeps its own id, and a base row whose copy is gone is plainly hidden. Keyed by
/// `ReferenceKey` and ordinal, never by naming a row across layers by its id.
pub(crate) fn in_place_references(
    overlay: &Store,
    base: &dyn OverlayBase,
    shadow: &ShadowedReads,
) -> Result<HashMap<i64, i64>, StoreError> {
    let rows = store_handle::database(overlay).rows();
    let mut in_place = HashMap::new();
    for key in &shadow.reference_overrides {
        in_place.extend(in_place_pairs(rows.as_ref(), base, shadow, key)?);
    }
    Ok(in_place)
}

/// Low bits that hold a layer's own SQLite row id; the bits above hold the layer's depth. 2^40 rows (about 10^12)
/// is far beyond any one index, and depth 1..=8388607 still fits an `i64` above them. The row ids a `LayeredStore`
/// hands out are made by `encode`, split by `decode` and placed by `belongs_to_base`.
const LOCAL_BITS: u32 = 40;
