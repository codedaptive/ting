use persistence_kit::RowStore;
use store_connection::Database;
use store_kit::StoreError;
use store_revisions::read_counter;
use store_schema::COPIED_IN_KEY;
use store_schema::INDEX_INCOMPLETE_KEY;
use store_schema::WRITE_COUNT_KEY;
use store_types::LayerState;
use store_types::StateRead;
use store_types::STATE_READ_TRIES;
use store_writes::delete_metadata;
use store_writes::upsert_metadata;

/// Up to `STATE_READ_TRIES` times: read `stamps`, run `read`, read `stamps` again. Equal stamps mean no write
/// transaction committed and none of the four keys the stamps read (`LayerState`'s three and the copied-in mark)
/// changed while it read, so its outcome is
/// the answer: `StateRead::Read` with the stamps' layer states, or its error as it
/// is. Stamps that moved are tried again, an error included, since the commit may have caused it. When every try
/// moved: `StateRead::Unsettled` with the last stamps seen, which the caller answers as `cut-short`, naming
/// `STATE_READ_TRIES` (server spec rule 46; `incomplete-index` is for a build or sync that did not finish). PersistenceKit has no read snapshot, so this bracket
/// stands in for one; it takes no writer lock and writes nothing. An error reading the stamps is returned at once.
pub fn read_settled<T>(
    stamps: impl Fn() -> Result<Vec<(u64, LayerState, bool)>, StoreError>,
    mut read: impl FnMut() -> Result<T, StoreError>,
) -> Result<StateRead<T>, StoreError> {
    let mut last = Vec::new();
    for _ in 0..STATE_READ_TRIES {
        let before = stamps()?;
        let outcome = read();
        let after = stamps()?;
        if before == after {
            return Ok(StateRead::Read { value: outcome?, states: layer_states(after) });
        }
        last = after;
    }
    Ok(StateRead::Unsettled { states: layer_states(last) })
}

fn layer_states(stamps: Vec<(u64, LayerState, bool)>) -> Vec<LayerState> {
    stamps.into_iter().map(|(_, state, _)| state).collect()
}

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
