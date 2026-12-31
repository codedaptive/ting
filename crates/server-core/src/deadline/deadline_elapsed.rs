use super::Deadline;
use std::time::Duration;

impl Deadline {
    pub fn elapsed(&self) -> Duration {
        match &self.0 {
            Some((clock, start, _)) => clock.now().saturating_duration_since(*start),
            None => Duration::ZERO,
        }
    }
}
