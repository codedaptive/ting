//! `with_cancel_mirror`: carry a run's stop flag into the extraction cancel token while the run's pool works.

use std::sync::atomic::AtomicBool;
use std::sync::mpsc::RecvTimeoutError;
use std::time::Duration;

use extract_base_context::ExtractCancel;

use crate::with_cancel_mirror_waiting::with_cancel_mirror_waiting;

/// Bounds how late a stop reaches the files being extracted without busy waiting; the end of `run` wakes the
/// mirror at once (the same trade as builder-process's `watch_stop_signal`).
const POLL: Duration = Duration::from_millis(50);

/// Returns `run()`, with `token` set once `flag` is. Without a flag it only runs `run`. With one, a set flag sets
/// the token before `run` starts; while `run` works, a scoped thread checks the flag and sets the token when it sees
/// it set, then waits up to `POLL` or until `run` returns, whichever comes first; when `run` returns the thread ends
/// at once, and the flag is checked a last time. When the OS refuses the thread, only the checks before and after
/// `run` are made. The token is never cleared.
pub fn with_cancel_mirror<R>(flag: Option<&AtomicBool>, token: &ExtractCancel, run: impl FnOnce() -> R) -> R {
    with_cancel_mirror_waiting(
        flag,
        token,
        |finished| finished.recv_timeout(POLL) == Err(RecvTimeoutError::Timeout),
        run,
    )
}
