//! Right and wrong entries counted per confidence band.
use std::collections::BTreeMap;

use crate::scorecard::confidence_band;
use crate::scorecard::ReturnedEntry;

/// (right, wrong) per (confidence band, name only): each right entry adds 1 to `.0` of its key, each wrong one to
/// `.1`. Only keys that occur are present.
pub fn band_tally(right: &[ReturnedEntry], wrong: &[ReturnedEntry]) -> BTreeMap<(&'static str, bool), (usize, usize)> {
    let mut out: BTreeMap<(&'static str, bool), (usize, usize)> = BTreeMap::new();
    for entry in right {
        out.entry((confidence_band(entry.confidence), entry.name_only)).or_default().0 += 1;
    }
    for entry in wrong {
        out.entry((confidence_band(entry.confidence), entry.name_only)).or_default().1 += 1;
    }
    out
}
