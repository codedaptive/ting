//! How one answer's returned entries met its expected rows.
use crate::scorecard::EntryTally;
use crate::scorecard::LabelRow;
use crate::scorecard::ReturnedEntry;

/// The tally, the expected rows no entry matched, the returned entries that did and did not match a row, and each
/// found row whose expected line differs from the matching entry's line. Every list is in input order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EntryMatch {
    pub tally: EntryTally,
    pub missed: Vec<LabelRow>,
    pub right: Vec<ReturnedEntry>,
    pub wrong: Vec<ReturnedEntry>,
    pub line_differs: Vec<(LabelRow, ReturnedEntry)>,
}
