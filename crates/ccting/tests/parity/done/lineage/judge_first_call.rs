use super::super::RuleOutcome::{self, Fail, Pass};
use super::super::RuleVerdict;

use super::LineageRun;

const FIRST_CALL_OWNER: &str = "server crates/server-host/src/protocol/cli_root.rs:127";
const RECORDED_OWNER: &str = "recorded: the build finished before a status could be taken";
const NO_BUILDING_OWNER: &str = "recorded: no building answer came before the level was ready";

type Row = (&'static str, RuleOutcome, &'static str);

pub fn judge_first_call(run: &LineageRun) -> Vec<RuleVerdict> {
    let Ok(levels) = run.fact("shape_levels").parse::<usize>() else {
        return Vec::new();
    };
    let broke = run.facts.iter().any(|(key, _)| key == "broke");
    (1..levels.min(8)).flat_map(|k| level_rows(run, k, broke)).collect()
}

fn level_rows(run: &LineageRun, k: usize, broke: bool) -> Vec<RuleVerdict> {
    let first = present(run, &format!("first_call_exit_{k}"));
    if first.is_none() && broke {
        return Vec::new();
    }
    let ready = present(run, &format!("ready_exit_{k}"));
    let builder = if run.fact(&format!("builder_line_{k}")).is_empty() {
        Fail("no builder job start line for the level's own build".into())
    } else {
        Pass
    };
    [
        Some(("", first_outcome(first), FIRST_CALL_OWNER)),
        ready.map(|_| ("/builder", builder, FIRST_CALL_OWNER)),
        status_row(present(run, &format!("status_building_{k}")), broke),
        ready_row(ready, broke),
    ]
    .into_iter()
    .flatten()
    .map(|(part, outcome, owner)| RuleVerdict {
        rule: 39,
        answer: format!("{}/first-call/level-{k}{part}", run.name),
        line: None,
        outcome,
        owner: owner.into(),
    })
    .collect()
}

fn present<'a>(run: &'a LineageRun, key: &str) -> Option<&'a str> {
    run.facts.iter().find(|(name, _)| name == key).map(|(_, value)| value.as_str())
}

fn first_outcome(exit: Option<&str>) -> RuleOutcome {
    match exit {
        None => Fail("no first-call record".into()),
        Some("75") => Pass,
        Some(exit) => Fail(format!("first answer exit {exit}, want 75: rule 39's building note")),
    }
}

fn status_row(status: Option<&str>, broke: bool) -> Option<Row> {
    let (outcome, owner) = match status {
        None if broke => return None,
        None => (Fail("no building-status record".into()), FIRST_CALL_OWNER),
        Some("taken exit 75") => (Pass, FIRST_CALL_OWNER),
        Some(value) if value.starts_with("taken exit ") => {
            let exit = &value["taken exit ".len()..];
            (Fail(format!("building status exit {exit}, want 75: rule 39's building note")), FIRST_CALL_OWNER)
        }
        Some("not taken: no building answer before ready") => (Pass, NO_BUILDING_OWNER),
        Some(value) if value.starts_with("not taken") => (Pass, RECORDED_OWNER),
        Some(value) => (Fail(format!("building status {value}")), FIRST_CALL_OWNER),
    };
    Some(("/building-status", outcome, owner))
}

fn ready_row(ready: Option<&str>, broke: bool) -> Option<Row> {
    let outcome = match ready {
        None if broke => return None,
        None => Fail("no ready answer".into()),
        Some("0") => Pass,
        Some(exit) => Fail(format!("ready exit {exit}, want 0")),
    };
    Some(("/ready", outcome, FIRST_CALL_OWNER))
}
