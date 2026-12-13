//! `Completeness`: the reasons one answer may be missing edges.

use crate::CompletenessReason;

/// The reasons that apply to one answer, in the order they were added, with the informational `DataFiles` count
/// among them; none but `DataFiles` means the answer is complete (SPEC-ting-server rule 45). `completeness_line` and
/// `completeness_json` print the reasons in rule 46's order.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Completeness {
    pub reasons: Vec<CompletenessReason>,
}
