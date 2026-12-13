//! The lock that serializes tests sharing the status registry, exported to other crates' tests as
//! `::repo_state_freshness::measurement_test_lock()`.

use std::sync::{Mutex, MutexGuard, PoisonError};

/// Serializes tests sharing the status registry, including other modules' unit tests such as server daemon-stop tests.
/// Those tests acquire it as `::repo_state_freshness::measurement_test_lock()`, which recovers from a poisoned lock.
pub(crate) static PROBES: Mutex<()> = Mutex::new(());

pub fn probe() -> MutexGuard<'static, ()> {
    PROBES.lock().unwrap_or_else(PoisonError::into_inner)
}
