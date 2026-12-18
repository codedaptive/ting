use super::Clock;
use std::sync::Arc;
use std::time::{Duration, Instant};

#[derive(Clone)]
pub struct Deadline(pub(super) Option<(Arc<dyn Clock>, Instant, Duration)>);

impl Deadline {
    pub fn unbounded() -> Self {
        Self(None)
    }

    pub fn after(clock: Arc<dyn Clock>, bound: Duration) -> Self {
        let start = clock.now();
        Self(Some((clock, start, bound)))
    }

    pub fn remaining(&self) -> Option<Duration> {
        let (clock, start, bound) = self.0.as_ref()?;
        Some(bound.saturating_sub(clock.now().saturating_duration_since(*start)))
    }
}
