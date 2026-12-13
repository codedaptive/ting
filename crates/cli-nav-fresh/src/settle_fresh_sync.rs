//! `settle_fresh_sync`: after the checkpoint, wait for a sync still running at the `--fresh` bound (fork 4fdda779
//! cli.ts:165-187, finishFreshWait).

use ::server_core::protocol::FreshSyncError;
use std::io::Write;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::Duration;

/// Waits up to `cap_ms` for the sync's answer; an answer, or a sync thread that is gone, writes nothing. Past the
/// cap the sync is left running in the server's index builder and one line on `err` says so.
pub fn settle_fresh_sync(settled: Receiver<Result<usize, FreshSyncError>>, cap_ms: u64, err: &mut dyn Write) {
    if let Err(RecvTimeoutError::Timeout) = settled.recv_timeout(Duration::from_millis(cap_ms)) {
        // The checkpoint is already written; a failed stderr write changes nothing about it.
        let _ = writeln!(
            err,
            "The sync started by --fresh is still running after CCTING_FRESH_SETTLE_TIMEOUT_MS ({cap_ms} ms); \
             exiting; the sync keeps running in the Ting server's index builder."
        );
    }
}
