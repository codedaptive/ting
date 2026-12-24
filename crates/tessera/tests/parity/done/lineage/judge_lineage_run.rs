use crate::done::{RuleOutcome, RuleVerdict};

use super::{
    judge_broke, judge_depth, judge_first_call, judge_guidance, judge_ninth, judge_parent_link, judge_parent_moves,
    judge_step, step_stage, LineageRun, StepFacts, SYNC_OWNER,
};

pub fn judge_lineage_run(run: &LineageRun, table: &str) -> Vec<RuleVerdict> {
    let fail = |why: &str| RuleVerdict {
        rule: 11,
        answer: format!("{}/run", run.name),
        line: None,
        outcome: RuleOutcome::Fail(why.into()),
        owner: SYNC_OWNER.into(),
    };
    let over_ceiling = run.fact("shape_levels").parse::<usize>().is_ok_and(|n| n > 8);
    let mut verdicts = judge_broke(run);
    if !run.guidance.is_empty() || (over_ceiling && verdicts.is_empty()) {
        let branches: Vec<&str> = run.fact("branches").split_whitespace().collect();
        if branches.is_empty() {
            verdicts.push(fail("missing branches"));
        }
        verdicts.extend(judge_guidance(&run.name, &run.guidance, run.fact("ting_version"), table, &branches));
    } else if run.steps.is_empty() {
        if verdicts.is_empty() {
            verdicts.push(fail("no answers"));
        }
    } else if let Some(key) =
        ["ting_root", "expected_root", "watch", "levels"].into_iter().find(|key| run.fact(key).is_empty())
    {
        verdicts.push(fail(&format!("missing {key}")));
    } else {
        let levels: usize = run.fact("levels").parse().unwrap_or(0);
        for (answer, ting, expected) in &run.steps {
            let edited = step_stage(answer).map(|(stage, _)| format!("edited {stage}"));
            let facts = StepFacts {
                ting_root: run.fact("ting_root"),
                expected_root: run.fact("expected_root"),
                watch: run.fact("watch"),
                levels,
                edited_file: edited.as_deref().map_or("", |key| run.fact(key)),
            };
            verdicts.push(judge_step(answer, ting, expected, &facts));
        }
    }
    verdicts.extend(judge_depth(run));
    verdicts.extend(judge_parent_link(run));
    verdicts.extend(judge_ninth(run));
    verdicts.extend(judge_first_call(run));
    verdicts.extend(judge_parent_moves(run));
    verdicts
}
