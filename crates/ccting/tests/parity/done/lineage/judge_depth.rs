use super::super::{RuleOutcome, RuleVerdict};

use super::LineageRun;

const DEPTH_OWNER: &str = "sync crates/repo-state/src/chain/read_folder_lineage.rs:6";

pub fn judge_depth(run: &LineageRun) -> Vec<RuleVerdict> {
    let Ok(levels) = run.fact("shape_levels").parse::<usize>() else {
        return Vec::new();
    };
    let broke = run.facts.iter().any(|(key, _)| key == "broke");
    (1..=levels.min(8))
        .filter_map(|n| {
            let outcome = match run.fact(&format!("depth_level_{n}")) {
                "" if broke => return None,
                "" => RuleOutcome::Fail("no depth read".into()),
                got if got.parse::<usize>() == Ok(n) => RuleOutcome::Pass,
                got => RuleOutcome::Fail(format!("depth {got}, shape says {n}")),
            };
            Some(RuleVerdict {
                rule: 81,
                answer: format!("{}/depth/level-{n}", run.name),
                line: None,
                outcome,
                owner: DEPTH_OWNER.into(),
            })
        })
        .collect()
}
