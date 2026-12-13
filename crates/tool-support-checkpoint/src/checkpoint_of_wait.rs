//! `checkpoint_of_wait`: the checkpoint a fresh wait ended at (fork 4fdda779 checkpoint.ts:248-263, checkpointOf).

use std::path::Path;

use ::repo_state::Vcs;

use crate::{read_checkpoint, AnswerCheckpoint, FreshWait};

/// Head and dirty are read as `read_checkpoint` reads them, with the wait's pending count, so `fresh` is that count
/// being `Some(0)`; the wait's time, bound and sync error are carried over.
pub fn checkpoint_of_wait(root: &Path, vcs: &dyn Vcs, wait: FreshWait) -> AnswerCheckpoint {
    AnswerCheckpoint {
        waited_ms: wait.waited_ms,
        timed_out: wait.timed_out,
        sync_error: wait.sync_error,
        ..read_checkpoint(root, vcs, || wait.pending)
    }
}
