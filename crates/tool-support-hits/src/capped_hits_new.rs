use crate::CappedHits;
use std::collections::HashMap;

impl CappedHits {
    /// Port of grep-core.ts `CappedHits.constructor`; a zero cap counts without retaining hits.
    pub fn new(ranks: HashMap<String, usize>, max_hits: usize) -> Self {
        Self { total: 0, ranks, max_hits, buffer: Vec::new(), peak_size: 0 }
    }
}
