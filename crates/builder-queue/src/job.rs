use serde::{Deserialize, Serialize};

/// Job kinds by their queue-file names (`sync`, `catch-up`, ...): the fork's kinds and Tessera's teardown,
/// housekeeping and maintenance steps. Ready SYNC-class jobs are leased before cold builds (`JobKind::is_cold`),
/// which are leased before maintenance (`JobKind::is_maintenance`); a running job is not preempted.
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
    /// The index build of a whole repository: minutes, so it waits behind every SYNC-class job.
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

impl JobKind {
    /// True for the COLD class (the fork's `COLD_KINDS`: `cold-build` alone), which waits behind every waiting
    /// SYNC-class job (SPEC item 10).
    pub fn is_cold(self) -> bool {
        matches!(self, JobKind::ColdBuild)
    }
}

impl JobKind {
    /// True for the four maintenance-window steps, which wait behind SYNC and COLD work (SPEC item 16).
    pub fn is_maintenance(self) -> bool {
        matches!(
            self,
            JobKind::MaintainCleanUp
                | JobKind::MaintainTruncateWal
                | JobKind::MaintainRemoveGone
                | JobKind::MaintainPins
        )
    }
}

/// A job and what it needs to run. Everything but `id` is the job's payload in the queue file (JSON), so a
/// restarted builder reads back the same job; `id` is the queue file's own id for it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueuedJob {
    /// The job's id in the queue file: 32 lowercase hex characters.
    #[serde(skip)]
    pub id: String,
    pub kind: JobKind,
    /// The project root the job works on.
    pub root: String,
    /// The name of the index folder under `root` the job works on (SPEC rule 39); `None` for the default folder,
    /// and then left out of the queue file. Kept apart from `root`, so a root's jobs under two folders never share
    /// a key.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folder: Option<String>,
    /// The paths a `WatchSync` syncs, relative to `root`; empty for every other kind.
    #[serde(default)]
    pub paths: Vec<String>,
    /// Other canonical roots the job reads or opens (a seed's source), which a release and a stop count as busy
    /// with the job too (4fdda779 queue.ts:56-61); empty for most jobs, and then left out of the queue file.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub also_roots: Vec<String>,
    /// How many times the job has been retried: 0 for a job as it was enqueued.
    #[serde(default)]
    pub attempt: u32,
    /// The queue clock's milliseconds before which the job is not leased (a retry's backoff); 0 for none.
    #[serde(default)]
    pub not_before_ms: u64,
}

/// A non-empty root for maintenance steps that apply to the builder as a whole. WAL TRUNCATE jobs instead use
/// their index's root, so each checkpoint names the index it concerns.
pub const MAINTENANCE_ROOT: &str = "(maintenance)";
