use super::super::RuleOutcome::{Fail, NotRun, Pass};
use super::super::{RuleOutcome, RuleVerdict};

use super::{compare_level, LineageRun, LEVEL_QUERIES};

pub fn level_tool_table(run: &LineageRun, verdicts: &[RuleVerdict]) -> String {
    let Some(k) = run.fact("shape_levels").parse::<usize>().ok().filter(|k| *k <= 8) else {
        return String::new();
    };
    let rule = "---|".repeat(LEVEL_QUERIES.len() + 1);
    let mut text = format!("\n| level | {} |\n|{rule}\n", LEVEL_QUERIES.join(" | "));
    let given = run.fact("layout") == "given";
    for n in 1..=k {
        let cells = LEVEL_QUERIES.map(|tool| {
            if given || n < k { compared_cell(run, verdicts, n, tool) } else { top_cell(run, verdicts, tool) }
        });
        text.push_str(&table_row(&n.to_string(), cells));
    }
    if given {
        text.push_str(&table_row(&format!("{k} cases"), LEVEL_QUERIES.map(|tool| top_cell(run, verdicts, tool))));
    }
    text
}

fn table_row(label: &str, cells: [String; LEVEL_QUERIES.len()]) -> String {
    format!("| {label} | {} |\n", cells.map(|cell| cell.replace('|', "\\|")).join(" | "))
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
