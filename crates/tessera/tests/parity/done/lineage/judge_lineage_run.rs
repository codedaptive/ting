use crate::done::{RuleOutcome, RuleVerdict};

use super::{judge_guidance, judge_step, LineageRun, SYNC_OWNER};

pub fn judge_lineage_run(run: &LineageRun, table: &str) -> Vec<RuleVerdict> {
    let fail = |why: &str| RuleVerdict {
        rule: 11,
        answer: format!("{}/run", run.name),
        line: None,
        outcome: RuleOutcome::Fail(why.into()),
        owner: SYNC_OWNER.into(),
    };
    let fact = |key: &str| run.facts.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str()).unwrap_or_default();
    let mut verdicts: Vec<_> = run.facts.iter().filter(|(k, _)| k == "broke").map(|(_, why)| fail(why)).collect();
    if !run.guidance.is_empty() || fact("levels").parse::<usize>().is_ok_and(|n| n > 8) {
        verdicts.extend(judge_guidance(&run.name, &run.guidance, fact("ting_version"), table));
    } else if run.steps.is_empty() {
        if verdicts.is_empty() {
            verdicts.push(fail("no answers"));
        }
    } else if let Some(key) = ["ting_root", "expected_root"].into_iter().find(|key| fact(key).is_empty()) {
        verdicts.push(fail(&format!("missing {key}")));
    } else {
        let (ting_root, expected_root) = (fact("ting_root"), fact("expected_root"));
        for (answer, ting, expected) in &run.steps {
            verdicts.push(judge_step(answer, ting, expected, ting_root, expected_root));
        }
    }
    verdicts
}
