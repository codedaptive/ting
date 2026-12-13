//! A freshness case's verdict on one step.
use crate::done::{RuleOutcome, RuleVerdict};

/// The verdict of `rule` on step `step` of `case`, answer id `case/<case>/<step>`: `judged` is the raw answer's line
/// that decides it, when one does, and its outcome (PASS, FAIL, or NOT RUN when the case did not happen as scripted).
pub fn case_verdict(rule: u8, case: &str, step: &str, judged: (Option<usize>, RuleOutcome), owner: &str) -> RuleVerdict {
    let (line, outcome) = judged;
    RuleVerdict { rule, answer: format!("case/{case}/{step}"), line, outcome, owner: owner.to_string() }
}
