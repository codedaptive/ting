use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum JobKind {
    /// A full sync of a held root a caller asked for; repeated ones for one root share one waiting job.
    Sync,
    /// The full sync after a root is taken (the changes made while nobody held it, or since its index was
    /// copied); retried with backoff while another writer holds the index.
    CatchUp,
    /// A sync of the paths the file watcher or a `syncPaths` request named.
    WatchSync,
    /// A copy of a sibling worktree's index for a root that has none.
    Seed,
    ColdBuild,
    /// The recovery of an index's secondary structures after a writable open found them stale.
    Recover,
    /// The writable open of a root's index (its migrations and repairs).
    Open,
    /// The removal of an index whose worktree is gone. The teardown feature brings its body; until then the builder
    /// fails the job as not available yet.
    Teardown,
    /// One pass of the housekeeping sweep. The housekeeping feature brings its body; until then the builder fails
    /// the job as not available yet.
    Housekeeping,
    /// Removal of finished rows from the builder queue.
    MaintainCleanUp,
    /// A WAL TRUNCATE checkpoint for the index at the job's root.
    MaintainTruncateWal,
    /// Removal of indexes whose worktrees are gone.
    MaintainRemoveGone,
    /// Bringing pinned standing worktrees current.
    MaintainPins,
}
