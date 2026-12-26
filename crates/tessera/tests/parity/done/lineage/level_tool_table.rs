use crate::done::RuleOutcome::{Fail, NotRun, Pass};
use crate::done::{RuleOutcome, RuleVerdict};

use super::{compare_level, LineageRun, LEVEL_QUERIES};

pub fn level_tool_table(run: &LineageRun, verdicts: &[RuleVerdict]) -> String {
    let Some(k) = run.fact("shape_levels").parse::<usize>().ok().filter(|k| *k <= 8) else {
        return String::new();
    };
    let rule = "---|".repeat(LEVEL_QUERIES.len() + 1);
    let mut text = format!("\n| level | {} |\n|{rule}\n", LEVEL_QUERIES.join(" | "));
    for n in 1..=k {
        let cells = LEVEL_QUERIES.map(|tool| {
            let cell = if n < k { compared_cell(run, verdicts, n, tool) } else { top_cell(run, verdicts, tool) };
            cell.replace('|', "\\|")
        });
        text.push_str(&format!("| {n} | {} |\n", cells.join(" | ")));
    }
    text
}

fn compared_cell(run: &LineageRun, verdicts: &[RuleVerdict], n: usize, tool: &str) -> String {
    let answer = format!("{}/level-{n}/head-fresh/{tool}", run.name);
    verdicts.iter().find(|v| v.answer == answer).map_or("no answer".into(), |v| outcome_text(&v.outcome))
}

fn top_cell(run: &LineageRun, verdicts: &[RuleVerdict], tool: &str) -> String {
    let suffix = format!("/{tool}");
    let own: Vec<&RuleVerdict> = verdicts
        .iter()
        .filter(|v| v.answer.ends_with(&suffix) && compare_level(&v.answer).is_none())
        .filter(|v| run.steps.iter().any(|(id, _, _)| *id == v.answer))
        .collect();
    if own.is_empty() {
        return "no answer".into();
    }
    own.iter().find(|v| !matches!(v.outcome, Pass)).map_or("match".into(), |v| {
        let step = v.answer.split('/').skip(1).take(2).collect::<Vec<_>>().join("/");
        format!("{step}: {}", outcome_text(&v.outcome))
    })
}

fn outcome_text(outcome: &RuleOutcome) -> String {
    match outcome {
        Pass => "match".into(),
        Fail(why) => why.clone(),
        NotRun(why) => format!("not run: {why}"),
    }
}
