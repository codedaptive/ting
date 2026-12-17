use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use shared::test_support::TempDir;
use builder_queue::{BuilderQueue, QueueClock};

/// A clock the test sets.
pub struct TestClock(AtomicU64);

impl TestClock {
    pub fn at(ms: u64) -> Arc<TestClock> {
        Arc::new(TestClock(AtomicU64::new(ms)))
    }

    pub fn set(&self, ms: u64) {
        self.0.store(ms, Ordering::SeqCst);
    }
}

impl QueueClock for TestClock {
    fn now_ms(&self) -> u64 {
        self.0.load(Ordering::SeqCst)
    }
}

/// A fresh state dir and a queue opened on it, with its clock at 1000 ms.
pub fn open_queue(name: &str) -> (TempDir, Arc<TestClock>, BuilderQueue) {
    let dir = TempDir::new(&format!("queue-{name}"));
    let clock = TestClock::at(1_000);
    let queue = BuilderQueue::open(&dir, clock.clone()).unwrap();
    (dir, clock, queue)
}
