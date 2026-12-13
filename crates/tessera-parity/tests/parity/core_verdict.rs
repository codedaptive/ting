//! How two answers to one core query compare, by their entries.
use crate::core_entry::CoreEntry;

/// The verdict of judge_core_answer: the same entries; no entries on both sides where either answer did not say
/// none or its run failed (a failure); or different entries, each side's own sorted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CoreVerdict {
    Same,
    NoEntries,
    Differ { only_left: Vec<CoreEntry>, only_right: Vec<CoreEntry> },
}
