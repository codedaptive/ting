//! One tool's score on one example repository.
use std::collections::BTreeMap;

use crate::scorecard::EntryTally;

/// `answers` holds a tally per core answer (`def`, `callers`, `callees`, `reach`); `bands` holds (right, wrong)
/// per (confidence band, name only); `reasons` is (named, expected) for the completeness reasons the labels expect
/// (server spec rule 45); `misses` is one line per missed row, wrong entry, absent answer or reason not named.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExampleScore {
    pub example: String,
    pub language: String,
    pub kind: String,
    pub answers: BTreeMap<String, EntryTally>,
    pub bands: BTreeMap<(&'static str, bool), (usize, usize)>,
    pub reasons: (usize, usize),
    pub misses: Vec<String>,
}
