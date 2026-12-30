//! The Done 11 summary line, the last line of the report; the harness step prints it again after the report.
use super::{XiuOutcome, XiuVerdict};

/// `done-11: judged <n> requirements plus <d> diagnostic: <p> PASS, <f> FAIL, <r> by review`, where `n` counts the
/// rows that are not diagnostic and `d` the diagnostic rows. bin/rust-step.sh reads the failure count as the number
/// before the `FAIL,` token.
pub fn summary_line(verdicts: &[XiuVerdict]) -> String {
    let count = |outcome: XiuOutcome| verdicts.iter().filter(|verdict| verdict.outcome == outcome).count();
    let diagnostic = count(XiuOutcome::Diagnostic);
    format!(
        "done-11: judged {} requirements plus {} diagnostic: {} PASS, {} FAIL, {} by review",
        verdicts.len() - diagnostic,
        diagnostic,
        count(XiuOutcome::Pass),
        count(XiuOutcome::Fail),
        count(XiuOutcome::ByReview)
    )
}
