use super::FreshBudget;
use std::time::Instant;

impl FreshBudget {
    pub fn start(total_ms: u64) -> Self {
        Self {
            started: Instant::now(),
            total_ms,
        }
    }
}
