use crate::done::{RuleOutcome, RuleVerdict};

use super::{judge_lineage_run, LineageRun};

const RUNS_OWNER: &str = "parity crates/tessera/tests/parity/scenarios/lineage/run-shape.sh";

pub fn judge_lineage_runs(runs: &[LineageRun]) -> Vec<RuleVerdict> {
    if runs.is_empty() {
        return vec![RuleVerdict {
            rule: 11,
            answer: "done-16/runs".into(),
            line: None,
            outcome: RuleOutcome::Fail("no lineage runs".into()),
            owner: RUNS_OWNER.into(),
        }];
    }
    runs.iter().flat_map(judge_lineage_run).collect()
}
