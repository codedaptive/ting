use super::super::RuleOutcome::{Fail, NotRun};
use super::super::RuleVerdict;

use super::{compare_level, LineageRun};

pub fn compare_cell(run: &LineageRun, verdicts: &[RuleVerdict], n: usize) -> String {
    let k = run.fact("shape_levels").parse::<usize>().unwrap_or(0);
    if k > 8 {
        return "-".into();
    }
    let matching: Vec<&RuleVerdict> = verdicts
        .iter()
        .filter(|v| match compare_level(&v.answer) {
            Some(level) => level == n,
            None => n == k && run.steps.iter().any(|(id, _, _)| *id == v.answer),
        })
        .collect();
    let total = matching.len();
    let failed = matching.iter().filter(|v| matches!(v.outcome, Fail(_))).count();
    let not_run = matching.iter().filter(|v| matches!(v.outcome, NotRun(_))).count();
    match (total, failed, not_run) {
        (0, _, _) => "not run".into(),
        (_, 0, 0) => format!("PASS {total}"),
        (_, 0, _) => format!("NOT RUN {not_run} of {total}"),
        _ => format!("FAIL {failed} of {total}"),
    }
}
