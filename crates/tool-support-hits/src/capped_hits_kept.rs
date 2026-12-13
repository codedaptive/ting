use crate::capped_hits_compare::capped_hits_compare;
use crate::{CappedHits, RawHit};

impl CappedHits {
    /// Port of grep-core.ts `CappedHits.kept`: retained hits in rank, line, code-unit path, arrival order.
    pub fn kept(&self) -> Vec<RawHit> {
        let mut sorted = self.buffer.clone();
        sorted.sort_by(|a, b| capped_hits_compare(&self.ranks, a, b));
        sorted.truncate(self.max_hits);
        sorted.into_iter().map(|(hit, _)| hit).collect()
    }
}
