//! A Done 11 outcome as the report's Result column shows it.
use std::fmt;

use super::XiuOutcome;

/// `PASS`, `FAIL`, `by review` or `diagnostic`.
impl fmt::Display for XiuOutcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            XiuOutcome::Pass => "PASS",
            XiuOutcome::Fail => "FAIL",
            XiuOutcome::ByReview => "by review",
            XiuOutcome::Diagnostic => "diagnostic",
        })
    }
}
