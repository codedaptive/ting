use crate::done::lineage::LineageRun;
use crate::done::{RuleOutcome, RuleVerdict};

use super::StorageStep;

pub fn judge_storage(run: &LineageRun, steps: &[StorageStep]) -> Vec<RuleVerdict> {
    if !steps.is_empty() || run.facts.iter().any(|(key, _)| matches!(key.as_str(), "broke" | "not_ready")) {
        return Vec::new();
    }
    vec![RuleVerdict {
        rule: 80,
        answer: format!("{}/storage", run.name),
        line: None,
        outcome: RuleOutcome::Fail("no storage record".into()),
        owner: "parity crates/tessera/tests/parity/scenarios/lineage/storage.sh".into(),
    }]
}
