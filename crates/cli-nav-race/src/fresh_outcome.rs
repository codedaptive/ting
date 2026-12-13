//! `FreshOutcome`: what a `--fresh` wait ended with (fork 4fdda779 checkpoint.ts:332-343, waitForFreshTracked's
//! checkpoint fields and `settled`).

use ::server_core::protocol::FreshSyncError;
use ::tool_support::checkpoint::FreshWait;
use std::sync::mpsc::Receiver;

/// The wait's pending count, time waited, bound and sync error, and `settled`: the answer of a sync still running
/// at the bound, `None` when no sync is.
pub struct FreshOutcome {
    pub wait: FreshWait,
    pub settled: Option<Receiver<Result<usize, FreshSyncError>>>,
}
