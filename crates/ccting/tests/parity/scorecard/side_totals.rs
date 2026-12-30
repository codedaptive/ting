//! One tool's scores summed over every example.
use std::collections::BTreeMap;

use crate::scorecard::EntryTally;

/// `by_kind` holds a tally per (kind of case, core answer); `bands`, `reasons` and `misses` are the examples'
/// own, added together (ExampleScore).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SideTotals {
    pub by_kind: BTreeMap<(String, String), EntryTally>,
    pub bands: BTreeMap<(&'static str, bool), (usize, usize)>,
    pub reasons: (usize, usize),
    pub misses: Vec<String>,
}
