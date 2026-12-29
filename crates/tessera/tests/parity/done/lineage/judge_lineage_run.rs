use super::super::{RuleOutcome, RuleVerdict};

use super::{
    compare_level, judge_broke, judge_depth, judge_first_call, judge_fresh_worktree, judge_guidance, judge_ninth,
    judge_parent_link, judge_parent_moves, judge_status_lineage, judge_step, step_stage, LineageRun, StepFacts,
    LEVEL_QUERIES, SYNC_OWNER,
};

const LEVEL_OWNER: &str = "parity crates/tessera/tests/parity/scenarios/lineage/level_compare.sh";

pub fn judge_lineage_run(run: &LineageRun) -> Vec<RuleVerdict> {
    let fail = |why: &str| failed(format!("{}/run", run.name), why.into(), SYNC_OWNER);
    let over_ceiling = run.fact("shape_levels").parse::<usize>().is_ok_and(|n| n > 8);
    let mut verdicts = judge_broke(run);
    let broke = !verdicts.is_empty();
    if !broke && run.fact("seconds_total").is_empty() {
        verdicts.push(fail("missing seconds_total"));
    }
    if !run.guidance.is_empty() || (over_ceiling && !broke) {
        let branches: Vec<&str> = run.fact("branches").split_whitespace().collect();
        if branches.is_empty() {
            verdicts.push(fail("missing branches"));
        }
        verdicts.extend(judge_guidance(&run.name, &run.guidance, &branches));
    } else if run.steps.is_empty() {
        if !broke {
            verdicts.push(fail("no answers"));
        }
    } else if let Some(key) =
        ["ting_root", "expected_root", "watch", "levels"].into_iter().find(|key| run.fact(key).is_empty())
    {
        verdicts.push(fail(&format!("missing {key}")));
    } else {
        verdicts.extend(judge_levels(run));
    }
    verdicts.extend(judge_head_status(run));
    verdicts.extend(judge_depth(run));
    verdicts.extend(judge_parent_link(run));
    verdicts.extend(judge_status_lineage(run));
    verdicts.extend(judge_ninth(run));
    verdicts.extend(judge_first_call(run));
    verdicts.extend(judge_parent_moves(run));
    verdicts.extend(judge_fresh_worktree(run));
    verdicts
}

fn judge_head_status(run: &LineageRun) -> Vec<RuleVerdict> {
    run.facts
        .iter()
        .filter_map(|(key, why)| {
            let n = key.strip_prefix("head_status_level_")?;
            Some(failed(format!("{}/level-{n}/head-fresh/fresh-status", run.name), why.clone(), SYNC_OWNER))
        })
        .collect()
}

fn judge_levels(run: &LineageRun) -> Vec<RuleVerdict> {
    let levels: usize = run.fact("levels").parse().unwrap_or(0);
    let mut verdicts: Vec<RuleVerdict> = run.steps.iter().map(|step| judge_level_step(run, step, levels)).collect();
    for n in 1..levels + usize::from(run.fact("layout") == "given") {
        for query in LEVEL_QUERIES {
            let answer = format!("{}/level-{n}/head-fresh/{query}", run.name);
            if !run.steps.iter().any(|(id, _, _)| *id == answer) {
                verdicts.push(failed(answer, "no answer".into(), LEVEL_OWNER));
            }
        }
    }
    verdicts
}

fn judge_level_step(
    run: &LineageRun,
    (answer, ting, expected): &(String, String, String),
    levels: usize,
) -> RuleVerdict {
    let level = compare_level(answer);
    let suffix = level.map_or(String::new(), |n| format!("_level_{n}"));
    let [ting_root, expected_root] = ["ting_root", "expected_root"].map(|key| format!("{key}{suffix}"));
    if let Some(key) = [&ting_root, &expected_root].into_iter().find(|key| run.fact(key).is_empty()) {
        return failed(answer.clone(), format!("missing {key}"), LEVEL_OWNER);
    }
    let stage = step_stage(answer);
    let stage_fact = |name: &str| {
        stage.as_ref().map_or("", |(stage, _)| run.fact(&format!("{name} {stage}")))
    };
    let facts = StepFacts {
        ting_root: run.fact(&ting_root),
        expected_root: run.fact(&expected_root),
        watch: run.fact("watch"),
        levels: level.unwrap_or(levels),
        edited_file: stage_fact("edited"),
        at_once_status: stage_fact("at-once"),
        fresh_answer: fresh_answer(run, answer),
    };
    judge_step(answer, ting, expected, &facts)
}

fn fresh_answer<'a>(run: &'a LineageRun, answer: &str) -> &'a str {
    let parts: Vec<&str> = answer.split('/').collect();
    let &[name, case, step, query] = parts.as_slice() else { return "" };
    if step_stage(answer).is_some_and(|(_, fresh)| fresh) {
        return "";
    }
    let id = format!("{name}/{case}/{step}-fresh/{query}");
    run.steps.iter().find(|(other, _, _)| *other == id).map_or("", |(_, ting, _)| ting)
}

fn failed(answer: String, why: String, owner: &str) -> RuleVerdict {
    RuleVerdict { rule: 11, answer, line: None, outcome: RuleOutcome::Fail(why), owner: owner.into() }
}
