use persistence_kit::RowStore;
use store_connection::Database;
use store_kit::StoreError;
use store_revisions::read_counter;
use graph_data::status::COPIED_IN_KEY;
use graph_data::status::INDEX_INCOMPLETE_KEY;
use graph_data::status::WRITE_COUNT_KEY;
use store_writes::delete_metadata;
use store_writes::upsert_metadata;

/// Commit a sync's metadata and clear the copied-in mark without changing any graph rows.
pub fn record_caught_up(db: &Database, metadata: &[(&str, &str)], updated_at: i64) -> Result<(), StoreError> {
    db.write_transaction(|rows| {
        for (key, value) in metadata {
            upsert_metadata(rows, key, value, updated_at)?;
        }
        delete_metadata(rows, COPIED_IN_KEY)
    })
}

/// Set the write count (`WRITE_COUNT_KEY`) to one more than it is, counting from 0 when it has never been written,
/// stamped `updated_at`, and delete the incomplete mark (`INDEX_INCOMPLETE_KEY`) and the copied-in mark
/// (`COPIED_IN_KEY`: a finished job ends a copy-in's catch-up, server spec rule 55); returns the new count. A plain
/// count of finished jobs (rule 52), not `bump_counter`'s clock start. An unreadable count fails and is
/// left as it is (`read_counter`). It checks no writer and opens no transaction; callers do.
pub fn record_finished_job(rows: &dyn RowStore, updated_at: i64) -> Result<u64, StoreError> {
    let count = read_counter(rows, WRITE_COUNT_KEY)?.unwrap_or(0).saturating_add(1);
    upsert_metadata(rows, WRITE_COUNT_KEY, &count.to_string(), updated_at)?;
    delete_metadata(rows, INDEX_INCOMPLETE_KEY)?;
    delete_metadata(rows, COPIED_IN_KEY)?;
    Ok(count)
}

/// `write_count`: how many index jobs have finished on this index.
pub fn write_count(db: &Database) -> Result<u64, StoreError> {
    Ok(read_counter(db.rows().as_ref(), WRITE_COUNT_KEY)?.unwrap_or(0))
}
