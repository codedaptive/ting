//! One rule's verdict on one answer, the unit the Done 7 and Done 13 to 15 checks return. A type with no behaviour
//! has no sibling test; render_verdicts' tests prove how it is read.

use super::RuleOutcome;

/// One rule's verdict on one answer: PASS, FAIL or NOT RUN, as `outcome` says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleVerdict {
    /// The server spec rule judged (39 for Done 7, 45 to 56 for Done 13 to 15).
    pub rule: u8,
    /// The answer's id: `<tool>/<query id>` for a query answer, `case/<case>/<step>` for a freshness case, a
    /// commands.tsv row's id or `control` for Done 7.
    pub answer: String,
    /// The 1-based line of the raw answer the verdict reads, when one line decides it.
    pub line: Option<usize>,
    /// What the rule found: PASS, FAIL with why, or NOT RUN with why it could not be judged.
    pub outcome: RuleOutcome,
    /// The owning zone and the file:line in the product that prints the judged shape, e.g.
    /// `tools crates/tool-support/src/completeness/reason_kind.rs:6`; for Done 7, the dispatch arm that routes the
    /// command, or the profile for its control.
    pub owner: String,
}
