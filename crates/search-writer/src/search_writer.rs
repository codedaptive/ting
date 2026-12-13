//! `SearchWriter`: the builder's side of the search sidecar.

use super::admit_writer_sidecar::admit_writer_sidecar;
use super::batch_op::BatchOp;
use super::writer_handles::open_writer_handles;
use super::writer_handles::WriterHandles;
use ::store::location::remove_database_files;
use search_sidecar::delta_path;
use search_sidecar::remove_base_files;
use search_sidecar::search_sidecar_path;
use search_sidecar::SearchMeta;
use std::path::Path;
use std::path::PathBuf;

/// Writes the search sidecar of one index; the builder is its only writer. A full index calls `rebuild` with every
/// node (a new base tier); a sync calls `replace_file` and `remove_file` for each file between `begin` and `commit`
/// (the delta tier, retiring the file's earlier rows); deleting the index calls `discard`. Every call follows the
/// store's own commit: the store is the truth, and a reader that sees the sidecar one batch late only misses or
/// over-offers ids, which ranking drops when the store does not return them.
///
/// A batch holds its `replace_file` and `remove_file` calls in memory; `commit` replays them, in call order, in one
/// sidecar transaction with the delta tier written in one transaction nested inside it, so both files' write locks
/// are taken at `commit` and its failures surface there. Both PersistenceKit transactions open and end inside
/// `commit`, so the batch's calls need not share a thread. A batch left open, because the caller stopped, is dropped
/// by the next `begin`, `rebuild` or `discard`; a failed `commit` ends its batch.
pub struct SearchWriter {
    /// The sidecar file (`search_sidecar_path`).
    pub(super) sidecar: PathBuf,
    /// The open connections; `None` from `open` until the first call that writes opens them, and after `discard`
    /// deleted this writer's own sidecar or a failed sidecar commit closed them, until the next write opens them again.
    pub(super) handles: Option<WriterHandles>,
    /// The totals and generations of the open batch, which `commit` counts the replayed calls into and writes;
    /// `None` outside a batch.
    pub(super) batch: Option<SearchMeta>,
    /// The meta `begin` read, untouched: `commit` refuses the batch when the sidecar no longer holds it
    /// (`check_begin_meta`). `None` outside a batch.
    pub(super) begin_meta: Option<SearchMeta>,
    /// The batch's `replace_file` and `remove_file` calls, in call order, for `commit` to replay.
    pub(super) pending: Vec<BatchOp>,
}

impl SearchWriter {
    /// A writer for the search sidecar of the index at `db_path` (`search_sidecar_path`). It keeps no connection open
    /// and creates no sidecar or delta file: the first call that writes opens the sidecar, creating it when missing and migrating an older
    /// format (`handles`), and the first `commit` creates the delta tier's file. An existing sidecar is looked at
    /// read-only (`admit_writer_sidecar`) so that one a newer Tessera wrote is refused here.
    pub fn open(db_path: &Path) -> Result<SearchWriter, String> {
        let sidecar = search_sidecar_path(db_path);
        admit_writer_sidecar(&sidecar)?;
        Ok(SearchWriter {
            sidecar,
            handles: None,
            batch: None,
            begin_meta: None,
            pending: Vec::new(),
        })
    }

    /// The open connections, opening (and so creating, or migrating) the sidecar when none are open: `open` opens
    /// none, so the first call that writes opens them here, as does the next one after `discard` or a failed commit
    /// closed them. Only the sidecar connection is opened here; the delta tier is opened by `commit`, and by `rebuild`
    /// to empty it.
    pub(super) fn handles(&mut self) -> Result<&WriterHandles, String> {
        let handles = match self.handles.take() {
            Some(handles) => handles,
            None => open_writer_handles(&self.sidecar)?,
        };
        Ok(self.handles.insert(handles))
    }

    /// The index at `db_path` was deleted: delete the sidecar beside it, with its `-wal` and `-shm`, the delta tier
    /// and every base tier. When that is this writer's own sidecar, its open batch is dropped and its
    /// connections closed first; the next call that writes opens a new, empty sidecar. The sidecar and delta files must go (the
    /// first error is returned); base files and SQLite's WAL files are best-effort, as `remove_database_files` and
    /// `remove_base_files` say.
    pub fn discard(&mut self, db_path: &Path) -> Result<(), String> {
        let sidecar = search_sidecar_path(db_path);
        if sidecar == self.sidecar {
            self.abort_batch();
            self.handles = None;
        }
        let removed = remove_database_files(&sidecar)
            .and_then(|()| remove_database_files(&delta_path(&sidecar)));
        remove_base_files(&sidecar, None);
        removed.map_err(|err| format!("search sidecar: deleting {}: {err}", sidecar.display()))
    }
}
