//! The result of one Done 11 row.

/// Whether the answers meet a requirement, a person must judge it from the code, or the row only reports what the
/// run saw (a diagnostic, never a failure).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum XiuOutcome {
    Pass,
    Fail,
    ByReview,
    Diagnostic,
}
