use crate::record_finished_job;
use graph_data::BatchReport;
use graph_data::IndexCompletion;
use graph_data::StoreBatch;
use persistence_kit::Column;
use persistence_kit::StoragePredicate;
use persistence_kit::StorageRow;
use persistence_kit::TypedValue;
use store_connection::Database;
use store_kit::StoreError;
use store_revisions::read_counter;
use store_row::RowError;
use graph_data::status::COPIED_IN_KEY;
use graph_data::status::INDEX_INCOMPLETE_KEY;
use graph_data::status::WRITE_COUNT_KEY;
use store_writes::check_removed_metadata;
use store_writes::delete_metadata;
use store_writes::upsert_metadata;
use store_writes::write_rows;

/// `begin_index_job`: set the incomplete mark a job's first write carries.
pub fn begin_index_job(db: &Database, updated_at: i64) -> Result<(), StoreError> {
    db.require_writer()?;
    upsert_metadata(db.rows().as_ref(), INDEX_INCOMPLETE_KEY, &updated_at.to_string(), updated_at)
}

/// `completion`: whether the index's last job finished.
pub fn completion(db: &Database) -> Result<IndexCompletion, StoreError> {
    if store_reads::metadata(db, INDEX_INCOMPLETE_KEY)?.is_some() {
        return Ok(IndexCompletion::Incomplete);
    }
    Ok(match read_counter(db.rows().as_ref(), WRITE_COUNT_KEY)? {
        Some(_) => IndexCompletion::Complete,
        None => IndexCompletion::Unrecorded,
    })
}

/// `copied_in`: whether this store's own copied-in mark is set.
pub fn copied_in(db: &Database) -> Result<bool, StoreError> {
    Ok(store_reads::metadata(db, COPIED_IN_KEY)?.is_some())
}

/// Commit the final rows, metadata changes, incremented write count and cleared job marks together.
pub fn finish_index_job_removing(
    db: &Database,
    batch: &StoreBatch,
    metadata: &[(&str, &str)],
    removed: &[&str],
    updated_at: i64,
) -> Result<(BatchReport, u64), StoreError> {
    check_removed_metadata(metadata, removed)?;
    db.write_transaction(|rows| {
        let report = write_rows(rows, batch)?;
        for (key, value) in metadata {
            upsert_metadata(rows, key, value, updated_at)?;
        }
        for key in removed {
            delete_metadata(rows, key)?;
        }
        Ok((report, record_finished_job(rows, updated_at)?))
    })
}

/// `mark_copied_in`: set the copied-in mark a copy-in leaves until its catch-up finishes.
pub fn mark_copied_in(db: &Database, updated_at: i64) -> Result<(), StoreError> {
    db.require_writer()?;
    upsert_metadata(db.rows().as_ref(), COPIED_IN_KEY, &updated_at.to_string(), updated_at)
}

/// `own_completion`: whether this store's own last job finished.
pub fn own_completion(db: &Database) -> Result<IndexCompletion, StoreError> {
    let keys = vec![TypedValue::Text(INDEX_INCOMPLETE_KEY.to_string()), TypedValue::Text(WRITE_COUNT_KEY.to_string())];
    let predicate = StoragePredicate::In(Column::new("project_metadata", "key"), keys);
    let rows = db
        .rows()
        .query_projected("project_metadata", &["key", "value"], Some(&predicate), &[], None, None)
        .map_err(StoreError::Kit)?;
    decode(&rows)
}

/// The completion the mark and count rows show: the mark wins, then a readable count.
fn decode(rows: &[StorageRow]) -> Result<IndexCompletion, StoreError> {
    if rows.iter().any(|row| is_key(row, INDEX_INCOMPLETE_KEY)) {
        return Ok(IndexCompletion::Incomplete);
    }
    match rows.iter().find(|row| is_key(row, WRITE_COUNT_KEY)) {
        Some(row) => count_value(row).map(|_| IndexCompletion::Complete),
        None => Ok(IndexCompletion::Unrecorded),
    }
}

fn is_key(row: &StorageRow, key: &str) -> bool {
    matches!(row.get("key"), Some(TypedValue::Text(text)) if text == key)
}

/// The count row's value as a decimal `u64`; any other value is corruption, as `read_counter` treats it.
fn count_value(row: &StorageRow) -> Result<u64, StoreError> {
    let unreadable = |value: String| StoreError::Row(RowError::UnknownValue { column: "value", value });
    match row.get("value") {
        Some(TypedValue::Text(text)) => text.parse().map_err(|_| unreadable(text.clone())),
        other => Err(unreadable(format!("{other:?}"))),
    }
}
