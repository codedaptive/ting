//! What a run-records file holds. A type with no behaviour has no sibling test.
use super::RunRecord;

/// The four runs, in interleave order, or why they could not happen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ColdIndexRuns {
    /// The four runs, orders 1 to 4.
    Ran(Vec<RunRecord>),
    /// The reason the drive gave for not running (off macOS, for instance).
    NotRun(String),
}
