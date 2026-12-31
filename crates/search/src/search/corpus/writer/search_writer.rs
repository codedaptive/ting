//! `SearchWriter`: the builder's side of the search sidecar.

use std::path::PathBuf;

use super::batch_op::BatchOp;
use super::writer_handles::WriterHandles;
use crate::search::corpus::search_meta::SearchMeta;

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
