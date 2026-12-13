use crate::insert_edges;
use crate::insert_nodes;
use crate::reference_values;
use persistence_kit::RowStore;
use persistence_kit::TypedValue;
use std::collections::BTreeMap;
use store_connection::Database;
use store_kit::StoreError;
use store_row::file_record_to_columns;
use store_row::storage_values;
use store_types::BatchReport;
use store_types::StoreBatch;

/// Set `key` to `value`, stamped `updated_at`, on `rows`, replacing any earlier value. It writes no revision and
/// checks no writer; callers do.
pub fn upsert_metadata(rows: &dyn RowStore, key: &str, value: &str, updated_at: i64) -> Result<(), StoreError> {
    let values = BTreeMap::from([
        ("key".to_string(), TypedValue::Text(key.to_string())),
        ("value".to_string(), TypedValue::Text(value.to_string())),
        ("updated_at".to_string(), TypedValue::Int(updated_at)),
    ]);
    rows.upsert("project_metadata", values, &["key".to_string()]).map(|_| ()).map_err(StoreError::Kit)
}

/// `write_batch`: write nodes, edges, references and file records in one transaction.
pub fn write_batch(db: &Database, batch: &StoreBatch) -> Result<BatchReport, StoreError> {
    db.write_transaction(|rows| write_rows(rows, batch))
}

/// `write_batch_with_metadata`: write a batch's rows and set metadata values in one transaction.
pub fn write_batch_with_metadata(
    db: &Database,
    batch: &StoreBatch,
    metadata: &[(&str, &str)],
    updated_at: i64,
) -> Result<BatchReport, StoreError> {
    db.write_transaction(|rows| {
        let report = write_rows(rows, batch)?;
        for (key, value) in metadata {
            upsert_metadata(rows, key, value, updated_at)?;
        }
        Ok(report)
    })
}

/// Write `batch` on `rows` (the caller's transaction): nodes replace a stored id, and a node of a segmentable kind
/// adds its name's segment vocabulary rows (`insert_nodes`); edges keep a stored duplicate;
/// references are stored pending; file records replace a stored path. `Store::write_batch`,
/// `Store::replace_file_rows` and `Store::persist_resolve_batch` run it.
pub fn write_rows(rows: &dyn RowStore, batch: &StoreBatch) -> Result<BatchReport, StoreError> {
    let mut report = BatchReport::default();
    insert_nodes(rows, batch.nodes, &mut report)?;
    insert_edges(rows, batch.edges, &mut report)?;
    for reference in batch.references {
        rows.insert("unresolved_refs", reference_values(reference)?).map_err(StoreError::Kit)?;
        report.references += 1;
    }
    for file in batch.files {
        let values = storage_values(file_record_to_columns(file).map_err(StoreError::Row)?);
        rows.upsert("files", values, &["path".to_string()]).map_err(StoreError::Kit)?;
        report.files += 1;
    }
    Ok(report)
}
