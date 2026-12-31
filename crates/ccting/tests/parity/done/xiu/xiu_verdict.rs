//! One row of the Done 11 report.
use super::{XiuOutcome, XiuOwner};

/// A requirement's id, the spec line it comes from (`:13`), its outcome, what the answers showed and who owns a
/// failure.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct XiuVerdict {
    pub id: String,
    pub spec_line: &'static str,
    pub outcome: XiuOutcome,
    pub answer: String,
    pub owner: XiuOwner,
}
