//! The machine server's housekeeping timer (fork 4fdda779 teardown.ts:545-559).

use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;

/// One thread that runs a housekeeping pass every interval until `stop`, started with `HousekeepingTimer::start`.
/// Passes run one after another on that thread, so a pass never runs twice at once, and the next interval starts
/// when a pass ends: a tick that would have come while a pass ran is skipped, as in the fork.
pub struct HousekeepingTimer {
    /// True once `stop` has been called; the condvar beside it is signalled then, so the waiting thread sees it at
    /// once.
    pub(super) stopped: Arc<(Mutex<bool>, Condvar)>,
    pub(super) thread: Mutex<Option<JoinHandle<()>>>,
}
