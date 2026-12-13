//! `SyncScope`: the paths one sync reconciles, and how they were chosen.

use ::repo_state_candidates::sync_candidate::SyncCandidate;

/// What `sync_repo_counted` or `sync_paths_counted` hands `run_sync`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct SyncScope {
    /// Every path to reconcile, sorted, each once.
    pub(super) candidates: Vec<SyncCandidate>,
    /// The fork's `filesChecked`: files discovery found for a whole-tree sync, paths named for a sync of paths.
    pub(super) files_checked: usize,
    /// Whole-tree discovery's paths for framework detection; named-path syncs use the store and additions.
    pub(super) scanned: Option<Vec<String>>,
    /// A whole-tree reconcile (git state is recorded as a full write) rather than named paths.
    pub(super) full: bool,
    /// The three not-indexed counts (`not_indexed_pairs`, server spec rule 46): `Some` for a whole-tree walk, the pairs
    /// from its scan, which its finish writes; `None` for named paths, which leave the stored counts.
    pub(super) not_indexed: Option<[(&'static str, String); 3]>,
}
