use crate::done::{RuleOutcome, RuleVerdict};

use super::{judge_guidance, judge_step, step_stage, LineageRun, StepFacts, SYNC_OWNER};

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
        let branches: Vec<&str> = fact("branches").split_whitespace().collect();
        if branches.is_empty() {
            verdicts.push(fail("missing branches"));
        }
        verdicts.extend(judge_guidance(&run.name, &run.guidance, fact("ting_version"), table, &branches));
    } else if run.steps.is_empty() {
        if verdicts.is_empty() {
            verdicts.push(fail("no answers"));
        }
    } else if let Some(key) =
        ["ting_root", "expected_root", "watch", "levels"].into_iter().find(|key| fact(key).is_empty())
    {
        verdicts.push(fail(&format!("missing {key}")));
    } else {
        let levels: usize = fact("levels").parse().unwrap_or(0);
        for (answer, ting, expected) in &run.steps {
            let edited = step_stage(answer).map(|(stage, _)| format!("edited {stage}"));
            let facts = StepFacts {
                ting_root: fact("ting_root"),
                expected_root: fact("expected_root"),
                watch: fact("watch"),
                levels,
                edited_file: edited.as_deref().map_or("", fact),
            };
            verdicts.push(judge_step(answer, ting, expected, &facts));
        }
    }
    verdicts
}
