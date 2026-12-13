//! `next_run_id`: a fresh id for a resolver run.

use std::sync::atomic::{AtomicU64, Ordering};

/// The next id handed out; 0 is never one, as it stands for "no run" on a thread.
static NEXT: AtomicU64 = AtomicU64::new(1);

/// A run id no other call in this process has been given: distinct across threads and
/// resolvers, and never 0.
pub fn next_run_id() -> u64 {
    NEXT.fetch_add(1, Ordering::Relaxed)
}
