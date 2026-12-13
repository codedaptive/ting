use persistence_kit::Column;
use persistence_kit::IsolationLevel;
use persistence_kit::RowStore;
use persistence_kit::Storage;
use persistence_kit::StorageError;
use persistence_kit::StoragePredicate;
use persistence_kit::StorageResult;
use persistence_kit::TypedValue;
use std::collections::BTreeMap;
use store_kit::StoreError;

/// Run `work` inside one `Storage::transaction` (SQLite's `BEGIN IMMEDIATE`, which takes the write lock up front).
/// `work` writes through the caller's own row handle on the same storage and thread, and the Kit runs every such
/// write inside the transaction. `work`'s value is returned once the transaction commits. An error from `work`
/// rolls everything back and is returned unchanged. A transaction that fails before `work` runs is returned as
/// `StoreError::Kit`. A failed `COMMIT` calls `on_failed_commit` and is returned as `StoreError::Kit`: the Kit rolls
/// the transaction back itself (`nest_commit`), and the caller still replaces its connection
/// (`Database::write_transaction`).
pub fn in_transaction<T>(
    storage: &dyn Storage,
    work: impl FnOnce() -> Result<T, StoreError>,
    on_failed_commit: impl FnOnce(),
) -> Result<T, StoreError> {
    let mut work = Some(work);
    let mut outcome = None;
    let transaction = storage.transaction(IsolationLevel::Serializable, &mut |_tx| {
        let Some(work) = work.take() else {
            return Err(block_error("the work already ran"));
        };
        let result = work();
        let failed = result.is_err();
        outcome = Some(result);
        if failed {
            return Err(block_error("the work failed; rolled back"));
        }
        Ok(())
    });
    match (transaction, outcome) {
        (_, Some(Err(err))) => Err(err),
        (Ok(()), Some(Ok(value))) => Ok(value),
        (Err(err), Some(Ok(_))) => {
            on_failed_commit();
            Err(StoreError::Kit(err))
        }
        (Err(err), None) => Err(StoreError::Kit(err)),
        (Ok(()), None) => Err(StoreError::Kit(block_error("the transaction did not run the work"))),
    }
}

/// A Kit error for `reason`. The block returns one to make the Kit roll back; when `work` failed, `in_transaction`
/// returns `work`'s own error in its place.
fn block_error(reason: &str) -> StorageError {
    StorageError::BackendError { underlying: format!("in_transaction: {reason}") }
}

/// True for `nodes`, `edges`, `unresolved_refs`, `files`, the BM25 count tables `search_lengths` and
/// `search_terms`, and an overlay's `path_tombstones`, `edge_overrides` and `reference_overrides`: rows written to or
/// removed from them change what the index says (a `files` update or upsert only outside its stat columns,
/// `is_file_stat_column`), so `Store::fill_search_counts` moves the content revision as a node write does, and a
/// tombstone or override moves it because it changes what a stack over the overlay answers. A full index never writes
/// the three overlay tables. `project_metadata` and every other table are not content.
pub(crate) fn is_content_table(table: &str) -> bool {
    matches!(
        table,
        "nodes"
            | "edges"
            | "unresolved_refs"
            | "files"
            | "search_lengths"
            | "search_terms"
            | "path_tombstones"
            | "edge_overrides"
            | "reference_overrides"
    )
}

/// True for `size` and `modified_at`: a sync refreshes them when a file is touched but its content is unchanged,
/// so a write of only these is not a content change. Every other `files` column says what was indexed.
fn is_file_stat_column(column: &str) -> bool {
    matches!(column, "size" | "modified_at")
}

/// Whether setting `values` on rows of `table` is a content change, given that it changed at least one row: on
/// `files` only when it sets a column other than the stat ones (`is_file_stat_column`), elsewhere when `table`
/// is a content table (`is_content_table`).
pub(crate) fn update_changes_content(table: &str, values: &BTreeMap<String, TypedValue>) -> bool {
    match table {
        "files" => values.keys().any(|column| !is_file_stat_column(column)),
        _ => is_content_table(table),
    }
}

/// Whether upserting `values` into `table` on `rows` changes index content; call it before the upsert. On `files`:
/// false only when a stored row with the same `path` exists and holds `values`, compared as `TypedValue`s, in
/// every column but the stat ones (`is_file_stat_column`); one primary-key read of the columns `values` names.
/// `values` are the row as the store writes it (`storage_values`), and the Kit reads a stored row back as the same
/// values, so an unchanged `errors` JSON text or `generated` flag compares equal. Values without a `path` cannot
/// be matched and count as a change. On any other table: whether it is a content table (`is_content_table`).
pub(crate) fn upsert_changes_content(
    rows: &dyn RowStore,
    table: &str,
    values: &BTreeMap<String, TypedValue>,
) -> StorageResult<bool> {
    if table != "files" {
        return Ok(is_content_table(table));
    }
    let Some(path) = values.get("path") else {
        return Ok(true);
    };
    let columns: Vec<&str> = values.keys().map(String::as_str).collect();
    let by_path = StoragePredicate::Eq(Column::new("files", "path"), path.clone());
    let stored = rows.query_projected("files", &columns, Some(&by_path), &[], Some(1), None)?;
    let Some(stored) = stored.into_iter().next() else {
        return Ok(true);
    };
    Ok(values
        .iter()
        .filter(|(column, _)| !is_file_stat_column(column))
        .any(|(column, value)| stored.get(column) != Some(value)))
}
