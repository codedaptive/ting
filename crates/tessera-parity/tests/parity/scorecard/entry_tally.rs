//! The counts behind one answer's recall, precision and line check.

/// Recall is `found`/`expected` (expected entries some returned entry matches); precision is `right`/`returned`
/// (returned entries some expected entry matches). `line_differs` counts the found entries, matched on (symbol,
/// file), whose expected line differs from the returned one: the line is a second check, not part of the match.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EntryTally {
    pub expected: usize,
    pub found: usize,
    pub returned: usize,
    pub right: usize,
    pub line_differs: usize,
}
