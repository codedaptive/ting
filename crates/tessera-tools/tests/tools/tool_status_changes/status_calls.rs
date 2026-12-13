//! Serializes the tests that call `status` through the registry with a real measurement, extends the
//! measurement timeout, and ends workers before fixture removal. The shared measurement has two worker slots, and
//! `tool_checkpoint` sets the process default timeout to zero under this lock, so a registry status call outside it
//! could turn a locked test's count into unknown.

use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

// Tests need measured Changes-since-index counts even under load, not unknown after a short timeout.
// set_default_measurement_timeout saturates this at u64::MAX nanoseconds (about 584 years);
// the owner wait subtracts elapsed time from that bound. Production retains its 8 s default.
const STATUS_MEASUREMENT_BOUND: Duration = Duration::MAX;

static STATUS_CALLS: Mutex<()> = Mutex::new(());

struct StatusCalls {
    _held: MutexGuard<'static, ()>,
}

/// The returned value holds the lock until dropped and ends measurements before releasing it.
/// Bind it to a named local (`let _status = ...`) declared after the fixture, because `_` drops at once.
#[must_use]
pub(crate) fn status_calls() -> impl Sized {
    let _held = STATUS_CALLS.lock().unwrap_or_else(PoisonError::into_inner);
    // This process-wide default is local to the tests/tools process; sync tests in the lib test process
    // retain the 8 s default. The status tool constructs its options from this default.
    ::repo_state_freshness::set_default_measurement_timeout(STATUS_MEASUREMENT_BOUND);
    StatusCalls { _held }
}

impl Drop for StatusCalls {
    fn drop(&mut self) {
        // Drop ends measurements while the lock is held; shutdown waits for workers without a total time bound.
        ::repo_state_freshness::end_freshness_measurements();
    }
}
