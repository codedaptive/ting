//! `SearchWriter::commit`.

use super::replay_batch::replay_batch;
use super::run_in_transaction::run_in_transaction;
use super::run_in_transaction::TransactionFailure;
use super::search_writer::SearchWriter;
use persistence_kit::RowStore;
use search_sidecar::read_search_meta;
use search_sidecar::write_search_meta;
use search_sidecar::SearchMeta;
use std::sync::Arc;

impl SearchWriter {
    /// End the batch `begin` started. The delta tier is opened first (`WriterHandles::open_delta`), which creates its
    /// file on the first commit. Both files' write locks are taken here: a sidecar transaction
    /// (`run_in_transaction`) checks the sidecar still holds the meta `begin` read (`check_begin_meta`), then opens
    /// the delta tier's transaction inside it, replays the held `replace_file` and `remove_file` calls in call order
    /// through both (`replay_batch`), bumps the delta generation so readers reload the delta, and writes the live
    /// corpus totals. The delta commits when that inner block ends; the sidecar commits last. Readers take the sidecar
    /// as the truth: if its commit fails after the delta committed, the delta holds postings no live `search_docs` row
    /// names, and readers drop them.
    ///
    /// Every failure ends the batch. A failure opening the delta keeps the connections. One before the delta commits
    /// rolls both back. A failed sidecar commit closes the writer's connections instead, since it may leave the
    /// connection's transaction state unknown; the next call opens them again. Whatever the outcome, the delta's Kit
    /// store drops any index it built from the tables while the delta transaction was open.
    pub fn commit(&mut self) -> Result<(), String> {
        let (Some(handles), Some(batch), Some(begin)) =
            (self.handles.as_mut(), self.batch, self.begin_meta)
        else {
            return Err("search sidecar: commit without begin".to_string());
        };
        let storage = Arc::clone(&handles.storage);
        let delta = match handles.open_delta(&self.sidecar) {
            Ok(delta) => delta,
            Err(err) => {
                self.abort_batch();
                return Err(err);
            }
        };
        let pending = &self.pending;
        let outcome = run_in_transaction(storage.as_ref(), &mut |rows| {
            check_begin_meta(rows, &begin)?;
            run_in_transaction(delta.storage.as_ref(), &mut |delta_rows| {
                let mut meta = batch;
                replay_batch(rows, &delta.store, delta_rows, &mut meta, pending)?;
                meta.delta_generation += 1;
                write_search_meta(rows, &meta)
            })
            .map_err(|failure| match failure {
                TransactionFailure::Block(err) => err,
                TransactionFailure::Begin(err) => {
                    format!("search sidecar: begin on the delta tier: {err}")
                }
                TransactionFailure::Commit(err) => {
                    format!("search sidecar: committing the delta tier: {err}")
                }
            })
        });
        delta.store.invalidate();
        if matches!(outcome, Err(TransactionFailure::Commit(_))) {
            self.handles = None;
        }
        self.abort_batch();
        outcome.map_err(|failure| match failure {
            TransactionFailure::Block(err) => err,
            TransactionFailure::Begin(err) | TransactionFailure::Commit(err) => {
                format!("search sidecar: commit: {err}")
            }
        })
    }
}

/// `Ok` when the `search_meta` row `rows` reads (the default when there is none) equals `begin`, the meta `begin`
/// read. A batch holds no sidecar lock between `begin` and `commit`, so `commit` calls this inside its transaction:
/// a meta changed in between means another writer wrote the sidecar, and replaying this batch over its rows would
/// write totals counted from rows that are no longer there.
pub(super) fn check_begin_meta(rows: &dyn RowStore, begin: &SearchMeta) -> Result<(), String> {
    if read_search_meta(rows)?.unwrap_or_default() == *begin {
        return Ok(());
    }
    Err(
        "search sidecar: commit: the sidecar changed under the batch; another writer wrote it"
            .to_string(),
    )
}
