use crate::done::{RuleOutcome, RuleVerdict};

use super::LineageRun;

const PARENT_OWNER: &str = "parity crates/tessera/tests/parity/scenarios/lineage/run-shape.sh";

pub fn judge_parent_link(run: &LineageRun) -> Vec<RuleVerdict> {
    let Ok(levels) = run.fact("shape_levels").parse::<usize>() else {
        return Vec::new();
    };
    let verdict = |answer: String, outcome| RuleVerdict {
        rule: 81,
        answer,
        line: None,
        outcome,
        owner: PARENT_OWNER.into(),
    };
    match run.fact("attach") {
        "register-base" => vec![verdict(
            format!("{}/parent", run.name),
            RuleOutcome::NotRun("parent link not set: attach register-base".into()),
        )],
        "vcs-parent" => {
            let branches: Vec<&str> = run.fact("branches").split_whitespace().collect();
            let broke = run.facts.iter().any(|(key, _)| key == "broke");
            (2..=levels)
                .filter_map(|n| {
                    let key = format!("parent_level_{n}");
                    let outcome = link_outcome(run, &key, branches.get(n - 2).copied(), broke)?;
                    Some(verdict(format!("{}/parent/level-{n}", run.name), outcome))
                })
                .collect()
        }
        _ => Vec::new(),
    }
}

fn link_outcome(run: &LineageRun, key: &str, want: Option<&str>, broke: bool) -> Option<RuleOutcome> {
    if !run.facts.iter().any(|(k, _)| k == key) {
        return (!broke).then(|| RuleOutcome::Fail("no parent link read".into()));
    }
    let Some(want) = want else {
        return Some(RuleOutcome::Fail("missing branches".into()));
    };
    Some(match run.fact(key) {
        got if got == want => RuleOutcome::Pass,
        "" => RuleOutcome::Fail(format!("parent link missing, want {want}")),
        got => RuleOutcome::Fail(format!("parent link {got}, want {want}")),
    })
}
