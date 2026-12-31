use super::{Clock, Deadline};
use std::sync::Arc;
use std::time::{Duration, Instant};

impl Deadline {
    pub fn since(clock: Arc<dyn Clock>, start: Instant, bound: Duration) -> Self {
        Self(Some((clock, start, bound)))
    }
}
