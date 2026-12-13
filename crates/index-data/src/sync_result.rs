//! `SyncResult`: what a sync did.

use crate::IndexResult;

/// The fork's `SyncResult`, for `sync_repo` and `sync_paths`. The path lists are sorted. `added` and `modified` are
/// what the reconcile found: with `cancelled`, those past the point it stopped were not written, and the next sync
/// finds them again. `removed` holds only the files whose rows were deleted.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", bound = "")]
pub struct SyncResult<R = ()> {
    /// The sync ran to the end and every store write succeeded. A file's own error does not make it false.
    pub success: bool,
    /// The sync was cancelled; what was written before stays written.
    pub cancelled: bool,
    /// The fork's `filesChecked`: files discovery found for a whole-tree sync, distinct paths named for a sync of
    /// paths (removed ones too).
    pub files_checked: usize,
    /// Files indexed that were not before.
    pub added: Vec<String>,
    /// Indexed files whose content changed.
    pub modified: Vec<String>,
    /// Indexed files that are gone (deleted, out of scope, or no longer text to index); their rows are deleted.
    pub removed: Vec<String>,
    /// Indexed files whose content is the same: no work was done for them.
    pub unchanged: usize,
    /// The fork's `failedFilePaths`, sorted: unreadable files found during reconciliation (their rows kept), and
    /// re-extractions with `Deferred`, `Failed` or `ReadError` outcomes. Stored `Errored` results are not listed.
    pub failed: Vec<String>,
    /// Old nodes deleted, from removed and re-extracted files.
    pub nodes_removed: usize,
    /// Other files' edges moved onto the node that replaces their target in a re-extracted file.
    pub edges_reattached: usize,
    /// Other files' edges turned back into pending references because their target went away.
    pub references_resurrected: usize,
    /// The re-extraction of `added` and `modified`, as a cold build counts it: `files_discovered` is how many there
    /// were; the file counts, the errors, the rows written (moved edges and resurrected references included),
    /// whether resolution ran, and the timings (`scan_ms` is everything before the first removal: the walk or the
    /// scope matcher, the store's lookups, the reconcile; `total_ms` is the whole sync). Its own
    /// `warnings` stay empty: a sync's go in `warnings` below.
    pub extraction: IndexResult<R>,
    /// What went wrong outside the store without failing the sync: a search sidecar call that failed, a file that
    /// could not be read.
    pub warnings: Vec<String>,
}
