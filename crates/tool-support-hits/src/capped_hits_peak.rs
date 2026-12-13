use crate::CappedHits;

impl CappedHits {
    /// Port of grep-core.ts `CappedHits.peak`: the greatest number of buffered hits.
    pub fn peak(&self) -> usize {
        self.peak_size
    }
}
