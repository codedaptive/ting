//! `read_search_meta`: the sidecar's `search_meta` row.

use persistence_kit::{Column, RowStore, StoragePredicate, StorageRow, TypedValue};

use super::row_int::row_int;
use super::search_meta::SearchMeta;

/// The `search_meta` row, or `None` when the writer has not written one yet (no rebuild and no commit since the
/// sidecar was created). A row with no `store_revision` (format 1) or a null one has none, and one with no
/// `stamp_basis` (formats 1 to 3) or a null one names no basis.
pub fn read_search_meta(rows: &dyn RowStore) -> Result<Option<SearchMeta>, String> {
    let one = StoragePredicate::Eq(Column::new("search_meta", "id"), TypedValue::Int(1));
    let found = rows
        .query("search_meta", Some(&one), &[], Some(1), None)
        .map_err(|err| format!("search sidecar: reading search_meta: {err}"))?;
    let Some(row) = found.first() else {
        return Ok(None);
    };
    let int = |column| row_int(row, "search_meta", column);
    Ok(Some(SearchMeta {
        documents: int("documents")?,
        total_tokens: int("total_tokens")?,
        base_generation: int("base_generation")?,
        delta_generation: int("delta_generation")?,
        store_revision: store_revision(row)?,
        content_basis: content_basis(row)?,
    }))
}

/// The optional `stamp_basis` column: absent or null names no basis, 1 names `Store::content_revision`; any other
/// value is a file this code did not write.
fn content_basis(row: &StorageRow) -> Result<bool, String> {
    match row.get("stamp_basis") {
        None | Some(TypedValue::Null) => Ok(false),
        Some(TypedValue::Int(1)) => Ok(true),
        other => Err(format!(
            "search sidecar: search_meta.stamp_basis is {other:?}, not a stamp basis"
        )),
    }
}

/// The optional `store_revision` column: absent or null is `None`; anything but a non-negative integer is a file
/// this code did not write.
fn store_revision(row: &StorageRow) -> Result<Option<u64>, String> {
    match row.get("store_revision") {
        None | Some(TypedValue::Null) => Ok(None),
        Some(TypedValue::Int(value)) if *value >= 0 => Ok(Some(*value as u64)),
        other => Err(format!(
            "search sidecar: search_meta.store_revision is {other:?}, not a revision"
        )),
    }
}
