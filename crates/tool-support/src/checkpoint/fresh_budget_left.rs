use super::FreshBudget;
use std::time::Duration;

impl FreshBudget {
    pub fn left(&self) -> Duration {
        Duration::from_millis(self.total_ms).saturating_sub(self.started.elapsed())
    }
}
