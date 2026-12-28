use super::super::{RuleOutcome, RuleVerdict};

use super::LineageRun;

const PARENT_OWNER: &str = "parity crates/tessera/tests/parity/scenarios/lineage/run-shape.sh";

pub fn judge_parent_link(run: &LineageRun) -> Vec<RuleVerdict> {
    let Ok(levels) = run.fact("shape_levels").parse::<usize>() else {
        return Vec::new();
    };
    let branches: Vec<&str> = run.fact("branches").split_whitespace().collect();
    (1..=levels)
        .filter_map(|n| {
            let outcome = if n == 1 {
                link_outcome(run, "trunk", "trunk", branches.first().copied())
            } else {
                link_outcome(run, &format!("parent_level_{n}"), "parent link", branches.get(n - 2).copied())
            }?;
            Some(RuleVerdict {
                rule: 81,
                answer: format!("{}/parent/level-{n}", run.name),
                line: None,
                outcome,
                owner: PARENT_OWNER.into(),
            })
        })
        .collect()
}

fn link_outcome(run: &LineageRun, key: &str, what: &str, want: Option<&str>) -> Option<RuleOutcome> {
    let recorded = |key: &str| run.facts.iter().any(|(k, _)| k == key);
    if !recorded(key) {
        return (!recorded("broke")).then(|| RuleOutcome::Fail(format!("no {what} read")));
    }
    let Some(want) = want else {
        return Some(RuleOutcome::Fail("missing branches".into()));
    };
    Some(match run.fact(key) {
        got if got == want => RuleOutcome::Pass,
        "" => RuleOutcome::Fail(format!("{what} missing, want {want}")),
        got => RuleOutcome::Fail(format!("{what} {got}, want {want}")),
    })
}
