use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FreshBudget {
    pub started: Instant,
    pub total_ms: u64,
}

impl FreshBudget {
    pub fn start(total_ms: u64) -> Self {
        Self {
            started: Instant::now(),
            total_ms,
        }
    }

    pub fn left(&self) -> Duration {
        Duration::from_millis(self.total_ms).saturating_sub(self.started.elapsed())
    }
}
