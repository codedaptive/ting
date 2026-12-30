//! A judged requirement as a report row.
use super::{XiuOutcome, XiuOwner, XiuVerdict};

/// PASS with the `Ok` text as the answer, or FAIL with the `Err` text.
pub fn judged(id: &str, spec_line: &'static str, owner: XiuOwner, result: Result<String, String>) -> XiuVerdict {
    let (outcome, answer) = match result {
        Ok(answer) => (XiuOutcome::Pass, answer),
        Err(answer) => (XiuOutcome::Fail, answer),
    };
    XiuVerdict { id: id.to_string(), spec_line, outcome, answer, owner }
}
