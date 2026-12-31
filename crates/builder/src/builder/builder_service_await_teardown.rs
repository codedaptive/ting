#![cfg(any(test, feature = "test-support"))]

use std::time::{Duration, Instant};

use super::BuilderService;

impl BuilderService {

    pub fn await_teardown(&self, limit: Duration) -> Option<usize> {
        let deadline = Instant::now() + limit;

        let mut kept = self.teardown.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(joined) = self.teardown_joined.get() {
            return Some(*joined);
        }
        let mut state = self.shared.lock();
        if !state.stopped {
            return None;
        }
        while !state.teardown_done {
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return None;
            }
            state = self.shared.wait(state, left);
        }
        drop(state);
        let joined = kept.take()?.join().ok()?;
        Some(*self.teardown_joined.get_or_init(|| joined))
    }
}
