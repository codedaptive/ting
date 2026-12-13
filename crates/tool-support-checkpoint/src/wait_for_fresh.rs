//! `wait_for_fresh`: the bounded wait until the index matches the working tree (fork 4fdda779
//! checkpoint.ts:320-376).

use std::time::Duration;

use ::server_core::protocol::FreshSyncError;

use crate::{FreshWait, READ_ONLY_SYNC_ERROR};

/// Measures pending, then syncs and measures again while files are pending and time is left. With no `sync`
/// nothing is synced: fresh only when nothing is pending, else `READ_ONLY_SYNC_ERROR`. A `timeout_ms` of 0 syncs
/// nothing either: timed out unless nothing is pending. Lock contention, or a sync that leaves files pending, sleeps
/// one poll (never past the deadline) and tries again; a failed sync stops with its message, and a handle with no
/// builder stops as no handle does. An unmeasured count (`None`, as for an index not read as complete) counts as
/// pending. Time comes only from `clock_ms` and passes only through `sleep_ms`. Each sync is passed the time left
/// before the deadline; a sync that answers at or after the deadline ends the wait timed out, its error dropped. The
/// bound holds only as well as the sync honours the time it is passed: a `FreshSync` handle that races its
/// sync answers by then, while the trait's default `sync_within` calls `sync_now`, which blocks until the sync ends.
pub fn wait_for_fresh(
    measure: &mut dyn FnMut() -> Option<usize>,
    sync: Option<&mut dyn FnMut(Duration) -> Result<usize, FreshSyncError>>,
    timeout_ms: u64,
    poll_ms: u64,
    clock_ms: &dyn Fn() -> u64,
    sleep_ms: &mut dyn FnMut(u64),
) -> FreshWait {
    let start = clock_ms();
    let deadline = start.saturating_add(timeout_ms);
    let done = |pending, timed_out, sync_error| FreshWait {
        pending,
        waited_ms: clock_ms().saturating_sub(start),
        timed_out,
        sync_error,
    };
    let mut pending = measure();
    let Some(sync) = sync else {
        return done(pending, false, read_only_unless_fresh(pending));
    };
    if timeout_ms == 0 {
        return done(pending, pending != Some(0), None);
    }
    loop {
        if pending == Some(0) {
            return done(pending, false, None);
        }
        let now = clock_ms();
        if now >= deadline {
            return done(pending, true, None);
        }
        let outcome = sync(Duration::from_millis(deadline - now));
        if clock_ms() >= deadline {
            return done(measure(), true, None);
        }
        pending = measure();
        if let Some(sync_error) = stop_reason(outcome, pending) {
            return done(pending, false, sync_error);
        }
        if pending != Some(0) {
            sleep_ms(poll_ms.min(deadline.saturating_sub(clock_ms())));
        }
    }
}

/// `None` to keep waiting after this sync outcome; `Some` to stop, with the sync error to report.
fn stop_reason(outcome: Result<usize, FreshSyncError>, pending: Option<usize>) -> Option<Option<String>> {
    match outcome {
        Ok(_) | Err(FreshSyncError::LockContended(_)) => None,
        Err(FreshSyncError::Failed(message)) if message.is_empty() => Some(Some("sync failed".into())),
        Err(FreshSyncError::Failed(message)) => Some(Some(message)),
        Err(FreshSyncError::NoBuilder) => Some(read_only_unless_fresh(pending)),
    }
}

/// No sync error when nothing is pending; otherwise the session could not have synced it.
fn read_only_unless_fresh(pending: Option<usize>) -> Option<String> {
    (pending != Some(0)).then(|| READ_ONLY_SYNC_ERROR.into())
}
