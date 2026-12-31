use super::super::RuleOutcome::{Fail, NotRun};
use super::super::RuleVerdict;

pub(crate) fn run_verdict(verdicts: &[RuleVerdict]) -> &'static str {
    if verdicts.iter().any(|v| matches!(v.outcome, Fail(_))) {
        return "FAIL";
    }
    if verdicts.iter().any(|v| matches!(&v.outcome, NotRun(why) if why.starts_with("NOT READY"))) {
        return "NOT READY";
    }
    if verdicts.is_empty() || verdicts.iter().any(|v| matches!(v.outcome, NotRun(_))) {
        return "NOT RUN";
    }
    "PASS"
}
