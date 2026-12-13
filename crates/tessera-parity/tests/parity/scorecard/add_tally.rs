//! Adds one tally into a running total.
use crate::scorecard::EntryTally;

/// Adds `part` into `total` field by field.
pub fn add_tally(total: &mut EntryTally, part: EntryTally) {
    total.expected += part.expected;
    total.found += part.found;
    total.returned += part.returned;
    total.right += part.right;
    total.line_differs += part.line_differs;
}
