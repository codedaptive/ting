use super::super::{RuleOutcome, RuleVerdict};

use super::{LineageRun, SYNC_OWNER};

pub fn judge_broke(run: &LineageRun) -> Vec<RuleVerdict> {
    let layout = run.fact("layout");
    let not_ready = run.fact("not_ready").split_once(' ').filter(|_| matches!(layout, "sparse" | "given"));
    run.facts
        .iter()
        .filter(|(key, _)| key == "broke")
        .map(|(_, why)| RuleVerdict {
            rule: 11,
            answer: format!("{}/run", run.name),
            line: None,
            outcome: outcome(why, layout, not_ready),
            owner: SYNC_OWNER.into(),
        })
        .collect()
}

fn outcome(why: &str, layout: &str, not_ready: Option<(&str, &str)>) -> RuleOutcome {
    match not_ready {
        Some((level, seconds)) if why.starts_with(&format!("{level}: ")) => RuleOutcome::NotRun(format!(
            "NOT READY: sparse-not-ready (sync's open defect) at {level} of layout {layout} after {seconds} seconds; \
             not rerun"
        )),
        _ => RuleOutcome::Fail(why.into()),
    }
}
