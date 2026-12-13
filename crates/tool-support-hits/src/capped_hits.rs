use crate::RawHit;
use std::collections::HashMap;

/// Port of grep-core.ts `CappedHits`: count every hit and retain a bounded, deterministically ordered set.
#[derive(Debug)]
pub struct CappedHits {
    pub total: usize,
    pub(super) ranks: HashMap<String, usize>,
    pub(super) max_hits: usize,
    pub(super) buffer: Vec<(RawHit, usize)>,
    pub(super) peak_size: usize,
}
