use crate::Store;
use persistence_kit::{BulkWriteOptions, Storage};
use persistence_kit::StorageError;
use std::time::Duration;
use store_kit::StoreError;
use store_revisions::now_millis;

/// A Kit error reading `"{op}: {reason}"`. A bracket's block (`Store::with_cold_build`,
/// `Store::with_bulk_index_window`) returns one to fail the Kit's bracket, which closes it either way; when the
/// caller's own function failed, the bracket returns that function's error in its place.
pub(crate) fn bracket_error(op: &str, reason: &str) -> StorageError {
    StorageError::BackendError { underlying: format!("{op}: {reason}") }
}

/// How many BUSY failures the window waits out before it gives up. The lock it meets on a writer with no busy
/// handler is held briefly, by a reader re-reading the WAL index header; five doubling waits (31 ms of waiting in
/// all) are chosen to outlast a brief hold while keeping the waits well under a second.
const WINDOW_BUSY_RETRIES: u32 = 5;

/// The wait after the window's `failures`-th BUSY failure: 2^(failures-1) ms for 1 to `WINDOW_BUSY_RETRIES`
/// (1, 2, 4, 8, 16 ms), and None for 0 or past the bound, where the call gives up.
pub(crate) fn window_busy_pause(failures: u32) -> Option<Duration> {
    (1..=WINDOW_BUSY_RETRIES).contains(&failures).then(|| Duration::from_millis(1 << (failures - 1)))
}

impl Store {
    /// Run `f` once inside `Storage::with_indices_dropped` over `BULK_WINDOW_INDEXES`, on a writer only (a reader
    /// gets `StoreError::ReadOnly` and `f` never runs). The Kit drops those indexes, runs `f`, and recreates them
    /// from their declarations when `f` ends, so the run's row-by-row writes do not maintain them. Reads inside `f`
    /// answer the same as outside it, by other plans.
    ///
    /// `f`'s value is returned when the window closes cleanly. `f`'s own error is returned unchanged, also when a
    /// recreate failed too: the next `Store::open_writer` recreates a missing index. A Kit failure to drop, or to
    /// recreate after `f` succeeded, returns `StoreError::Kit`. On a writer with no busy handler (a busy timeout
    /// under a millisecond, zero included, which the Kit sets no handler for), a brief SQLITE_BUSY on a drop or a
    /// recreate is retried a few times (about 31 ms of waits in all, `window_busy_pause`) and `f` runs at most once;
    /// a writer with a busy timeout of a millisecond or more waits in SQLite and gets one attempt. A BUSY past the
    /// bound still returns `StoreError::Kit`. A panic in `f` unwinds through the Kit's window, which
    /// recreates the indexes and lets the panic carry on. After a crash inside the window, the next
    /// `Store::open_writer` recreates them (it applies the schema; a reader open does not).
    ///
    /// It nests with itself and with `Store::with_cold_build` in either order: an index stays dropped until the last
    /// window naming it closes. Call it outside `write_transaction`: the Kit runs each DROP and CREATE as its own
    /// write step, which inside the thread's open transaction runs in it (the DDL commits or rolls back with it, and a
    /// step that fails and makes SQLite roll back ends it). It is meant to wrap the unscoped resolve
    /// step of a cold build, inside `with_cold_build`.
    pub fn with_bulk_index_window<T>(&self, f: impl FnOnce(&Store) -> Result<T, StoreError>) -> Result<T, StoreError> {
        self.with_bulk_index_window_retrying(f, &mut std::thread::sleep)
    }

    /// Run a full build with relaxed durability on the writer. A power loss can damage this rebuildable index.
    /// The Kit restores normal durability on return, error or unwind. A reader gets `StoreError::ReadOnly`,
    /// writes nothing and `build` never runs. Before the bracket opens it makes one write of its own: the incomplete
    /// mark (`Store::begin_index_job`, server spec rule 56), its own commit; when that write fails its error is
    /// returned and `build` never runs. It never clears the mark: `build` does, by calling `Store::finish_index_job`
    /// as its last write when the job really finished, since only `build` knows that. A build that errors, panics,
    /// returns without finishing or is killed leaves the mark set.
    ///
    /// The Kit raises the WAL auto-checkpoint bound for the build, so its many commits fold into few checkpoints,
    /// then restores the bound and runs its TRUNCATE checkpoint, also when `build` fails: the WAL ends at zero bytes
    /// unless another connection holds a read snapshot, which stops the checkpoint short with the call still `Ok` (as
    /// `Store::fold_wal`). `build`'s value or its own error is returned; a bracket that fails to open or close returns
    /// `StoreError::Kit`. A panic in `build` unwinds through the Kit's bracket, which closes it on the way out (bound
    /// restored, TRUNCATE checkpoint run) and lets the panic carry on unchanged.
    ///
    /// Call it outside any write transaction: the closing checkpoint fails inside the calling thread's own open
    /// transaction. A commit that fails inside the bracket makes `write_transaction` replace the store's connection
    /// (`Database::reconnect`); the bracket keeps its handle on the old connection and closes there, so any later write
    /// `build` makes runs on the new connection at the default auto-checkpoint. This method does not stop `build` after
    /// a write error: `build` decides, and an error it returns is returned as it is. The index build that runs inside
    /// it ends on a failed write during extraction, but after a failed resolve commit it carries on, reports the
    /// failure in its result, and makes its closing writes on the new connection, ignoring their errors.
    pub fn with_cold_build<T>(&self, build: impl FnOnce(&Store) -> Result<T, StoreError>) -> Result<T, StoreError> {
        self.db().require_writer()?;
        self.begin_index_job(now_millis())?;
        let mut build = Some(build);
        let mut outcome = None;
        let storage = self.db().storage();
        let bracket = storage.with_bulk_writes_options(BulkWriteOptions::RELAXED_DURABILITY, &mut || {
            let Some(build) = build.take() else {
                return Err(bracket_error("with_cold_build", "the build already ran"));
            };
            if outcome.insert(build(self)).is_err() {
                return Err(bracket_error("with_cold_build", "the build failed"));
            }
            Ok(())
        });
        match (bracket, outcome) {
            (_, Some(Err(err))) => Err(err),
            (Ok(()), Some(Ok(value))) => Ok(value),
            (Err(err), _) => Err(StoreError::Kit(err)),
            (Ok(()), None) => {
                Err(StoreError::Kit(bracket_error("with_cold_build", "the bracket did not run the build")))
            }
        }
    }
}
