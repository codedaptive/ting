//! Missing reservations are not source slots and must never be spent.
use crate::ExploreAllocation;
impl ExploreAllocation {
    pub fn reserved(&self, path: &str) -> Option<usize> {
        self.allowances.iter().find(|(p, _)| p == path).map(|(_, n)| *n)
    }
}
