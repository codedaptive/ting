use super::Deadline;
use std::time::Instant;

impl Deadline {
    pub fn at(&self) -> Option<Instant> {
        let (_, start, bound) = self.0.as_ref()?;
        Some(*start + *bound)
    }
}
