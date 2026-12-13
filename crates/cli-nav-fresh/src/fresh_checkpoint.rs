//! `fresh_checkpoint`: the checkpoint a `--fresh` wait reports (fork 4fdda779 checkpoint.ts:249-263, checkpointOf;
//! :320-376, waitForFreshTracked).

use cli_nav_race::raced_fresh_wait;
use ::repo_state::Vcs;
use ::server_core::protocol::{FreshSync, FreshSyncError};
use ::tool_support::checkpoint::{checkpoint_of_wait, AnswerCheckpoint};
use std::path::Path;
use std::sync::mpsc::Receiver;

/// The fork's `DEFAULT_POLL_MS` (checkpoint.ts:52): the pause between syncs that left files pending.
const POLL_MS: u64 = 250;

/// `fresh_sync.hold` of `root` once, so the index builder holds it, then `raced_fresh_wait` over `measure`, each
/// round syncing `root` through `fresh_sync.sync_racing` with the time left of `timeout_ms`, then the checkpoint it
/// ended at (`checkpoint_of_wait`, head and dirty read through `vcs`) and the receiver of a sync still running at
/// the bound, which ended the wait timed out. Lock contention retries after a poll until the bound, which ends the
/// wait timed out. Err is why a sync failed, or that the handle has no builder while files are pending: the
/// command's error, not a checkpoint. Time comes only from `clock_ms` and passes only through `sleep_ms`.
pub fn fresh_checkpoint(
    root: &Path,
    vcs: &dyn Vcs,
    measure: &mut dyn FnMut() -> Option<usize>,
    fresh_sync: &dyn FreshSync,
    timeout_ms: u64,
    clock_ms: &dyn Fn() -> u64,
    sleep_ms: &mut dyn FnMut(u64),
) -> Result<(AnswerCheckpoint, Option<Receiver<Result<usize, FreshSyncError>>>), String> {
    fresh_sync.hold(root);
    let mut outcome = raced_fresh_wait(
        measure,
        &mut |left| fresh_sync.sync_racing(root, left),
        timeout_ms,
        POLL_MS,
        clock_ms,
        sleep_ms,
    );
    match outcome.wait.sync_error.take() {
        Some(why) => Err(why),
        None => Ok((checkpoint_of_wait(root, vcs, outcome.wait), outcome.settled)),
    }
}
