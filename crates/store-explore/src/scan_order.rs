use persistence_kit::Column;
use persistence_kit::StoragePredicate;
use persistence_kit::TypedValue;
use std::sync::PoisonError;
use store_connection::Database;
use store_connection::NameSubstringIndex;
use store_kit::StoreError;

pub(crate) const NAME_SUBSTRING_KINDS: [&str; 13] = [
    "class",
    "component",
    "constant",
    "enum",
    "function",
    "interface",
    "method",
    "protocol",
    "struct",
    "trait",
    "type_alias",
    "union",
    "variable",
];

/// PersistenceKit exposes no EXPLAIN. A name-free projection with unindexed updated_at prevents covering scans,
/// as nodes.* does. With only a kind constraint, the native order is checked against both supported orders.
/// LIKE's leading wildcard and NOT LIKE do not supply index bounds; the full-row oracle tests pin this choice
/// for single/multiple/duplicate/all supported kind shapes under both table and kind-index statistics.
/// The SQL fallback has no LIMIT or ORDER BY, so neither limit nor exclude-prefix adds a scan-order shape.
/// The orders lock is held only to look up or insert a shape, never across the calibration query. Two readers
/// that calibrate one shape at once on the same index run the same query and the first insert is kept; a commit
/// between them is caught by the caller's revision re-check, which retries.
pub(crate) fn name_substring_scan_order(
    store: &Database,
    index: &NameSubstringIndex,
    kinds: &[String],
) -> Result<Option<bool>, StoreError> {
    let orders = || index.orders.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(order) = orders().get(kinds) {
        return Ok(*order);
    }
    let predicate =
        StoragePredicate::In(Column::new("nodes", "kind"), kinds.iter().cloned().map(TypedValue::Text).collect());
    let rows = store
        .rows()
        .query_projected("nodes", &["id", "updated_at"], Some(&predicate), &[], None, None)
        .map_err(StoreError::Kit)?;
    let ids: Option<Vec<_>> = rows
        .iter()
        .map(|row| match row.values.get("id") {
            Some(TypedValue::Text(id)) => Some(id.as_str()),
            _ => None,
        })
        .collect();
    let mut entries: Vec<_> = index.entries.iter().filter(|e| kinds.contains(&e.1)).collect();
    let order = ids.and_then(|ids| {
        if ids.iter().copied().eq(entries.iter().map(|e| e.0.as_str())) {
            return Some(true);
        }
        entries.sort_unstable_by_key(|e| e.3);
        ids.iter().copied().eq(entries.iter().map(|e| e.0.as_str())).then_some(false)
    });
    // A different plan is not guessed: this shape continues through SQL.
    Ok(*orders().entry(kinds.to_vec()).or_insert(order))
}
