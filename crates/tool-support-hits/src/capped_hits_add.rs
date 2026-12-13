use crate::capped_hits_compare::capped_hits_compare;
use crate::{CappedHits, RawHit};

impl CappedHits {
    /// Port of grep-core.ts `CappedHits.add`: trim at twice the cap, retaining arrival as the last tie-break.
    pub fn add(&mut self, hit: RawHit) {
        let sequence = self.total;
        self.total += 1;
        if self.max_hits == 0 {
            return;
        }
        self.buffer.push((hit, sequence));
        self.peak_size = self.peak_size.max(self.buffer.len());
        if self.buffer.len() >= self.max_hits.saturating_mul(2) {
            self.buffer.sort_by(|a, b| capped_hits_compare(&self.ranks, a, b));
            self.buffer.truncate(self.max_hits);
        }
    }
}
