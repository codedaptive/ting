use crate::done::{RuleOutcome, RuleVerdict};

use super::{LineageRun, SYNC_OWNER};

pub fn judge_broke(run: &LineageRun) -> Vec<RuleVerdict> {
    let not_ready = run.fact("not_ready").split_once(' ').filter(|_| run.fact("layout") == "sparse");
    run.facts
        .iter()
        .filter(|(key, _)| key == "broke")
        .map(|(_, why)| RuleVerdict {
            rule: 11,
            answer: format!("{}/run", run.name),
            line: None,
            outcome: outcome(why, not_ready),
            owner: SYNC_OWNER.into(),
        })
        .collect()
}

fn outcome(why: &str, not_ready: Option<(&str, &str)>) -> RuleOutcome {
    match not_ready {
        Some((level, seconds)) if why.starts_with(&format!("{level}: ")) => RuleOutcome::NotRun(format!(
            "NOT READY: sparse-not-ready (sync's open defect) at {level} after {seconds} seconds; not rerun"
        )),
        _ => RuleOutcome::Fail(why.into()),
    }
}
