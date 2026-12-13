use crate::error::BuilderQueueError;
use crate::identity::QueueClock;
use crate::job::QueuedJob;
use crate::lease::BuilderLease;
use crate::storage::{builder_stream, open_kit};
use queuekit::{PersistenceKitBackend, QueueKit};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// The builder's queue: one job runs at a time; ready SYNC-class jobs precede cold builds, which precede
/// maintenance; first in, first out among ready jobs in each class. A running job is never preempted. A `Sync`
/// asked for while one of the same root waits shares it.
///
/// Every job is a row of the queue file (`BUILDER_QUEUE_FILENAME` in the state dir), so waiting jobs, and the one
/// running, survive the builder: the next builder to open the file runs them. The queue holds QueueKit's drain
/// lease on the file for as long as it lives, so one builder at a time uses it, and it claims every row after
/// it is written (a claim that fails leaves it to the next lease; intake passes `usize::MAX` as the claim's limit, so one claim takes every waiting row, in stamp
/// order; the Kit's claim has no priority order), keeping the order and the waiting list itself. A row is
/// finished when its job completes or fails, is coalesced into a waiting `Sync`, or cannot be read.
pub struct BuilderQueue {
    pub(crate) kit: QueueKit<PersistenceKitBackend>,
    pub(crate) path: PathBuf,
    pub(crate) clock: Arc<dyn QueueClock>,
    /// Claimed jobs not started, in enqueue order.
    pub(crate) waiting: Vec<QueuedJob>,
    pub(crate) running: Option<QueuedJob>,
    /// Set by `close`: refuse submissions, retries and leases, keeping waiting jobs for the next builder.
    pub(crate) closed: bool,
    /// A job row is written to the file and not yet claimed into `waiting` (`write`); the next `intake` (from a
    /// lease, a submit, a `fail` or an open) claims it.
    pub(crate) unclaimed: bool,
    /// The stamp of the last job written or read back (`next_stamp`).
    pub(crate) last_stamp: (i64, i32),
    /// Released when the queue is dropped: its heartbeat thread stops and releases the Kit lease.
    pub(crate) _lease: BuilderLease,
    #[cfg(feature = "test-support")]
    pub clean_ups: usize,
    /// Test-only: how many jobs `write` has written since the queue was opened.
    #[cfg(feature = "test-support")]
    pub submits: usize,
    /// Test-only fault hook: once the write whose count (`submits`, from 1) equals this has left its job unclaimed,
    /// the next `intake` returns a `Kit` error instead of claiming it, the error-after-the-write case. It fires
    /// once, so a later claim takes the job.
    #[cfg(feature = "test-support")]
    pub fail_submit_at: Option<usize>,
    /// Test-only fault hook: when set, `clean_up` returns this error instead of its count.
    #[cfg(feature = "test-support")]
    pub clean_up_error: Option<BuilderQueueError>,
}

impl BuilderQueue {
    /// Open (or create) the queue file in `state_dir` and take its Kit drain lease, heartbeating until drop.
    /// With the lease freshly taken, put every job a builder left claimed back into the queue, in stamp order.
    /// Done rows stay in the file: nothing deletes them, because QueueKit's `purge_completed` is not wired in yet.
    /// `BuilderQueueError::Busy` when another live builder holds the lease or this process holds the queue.
    ///
    /// A caller outside `run_builder` must hold the state folder's `builder.pid` while its jobs run: that lock keeps
    /// a second process off even if the 3 s lease lapses. `run_builder` removes it after bounded stop; a surviving
    /// in-process job then has only the drain lease against another process, and the Kit's same-process open guard.
    pub fn open(state_dir: &Path, clock: Arc<dyn QueueClock>) -> Result<BuilderQueue, BuilderQueueError> {
        let path = state_dir.join(BUILDER_QUEUE_FILENAME);
        let kit = open_kit(&path)?;
        let lease = BuilderLease::take(&path)?.ok_or_else(|| BuilderQueueError::Busy { path: path.clone() })?;
        kit.backend()
            .reclaim_in_flight_for_stream(&builder_stream())
            .map_err(|err| BuilderQueueError::Kit(err.to_string()))?;
        let mut queue = BuilderQueue {
            kit,
            path,
            clock,
            waiting: Vec::new(),
            running: None,
            closed: false,
            unclaimed: false,
            last_stamp: (0, 0),
            _lease: lease,
            #[cfg(feature = "test-support")]
            clean_ups: 0,
            #[cfg(feature = "test-support")]
            submits: 0,
            #[cfg(feature = "test-support")]
            fail_submit_at: None,
            #[cfg(feature = "test-support")]
            clean_up_error: None,
        };
        queue.intake()?;
        Ok(queue)
    }
}

/// The builder queue's file in the machine's state dir (`$XDG_STATE_HOME/ccting` when absolute, else
/// `~/.local/state/ccting`; `CCTING_STATE_DIR` overrides), beside the server's socket and log. The builder is
/// one process per machine, so its queue is one file per machine. The name carries Ting's, as `ccting.db` does;
/// QueueKit's drain lease sits beside it as `ccting-builder.drain.lease`, named after the queue's stream id
/// (`builder_stream`).
pub const BUILDER_QUEUE_FILENAME: &str = "ccting-builder-queue.db";
