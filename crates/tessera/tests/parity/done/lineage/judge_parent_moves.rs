use serde_json::Value;

use crate::done::freshness::split_raw;
use crate::done::RuleOutcome::{self, Fail, Pass};
use crate::done::RuleVerdict;

use super::{graph_job_lines, index_state_pins, LineageRun};

const PINS_OWNER: &str = "tools crates/tool-support/src/completeness/index_state_json.rs:18";
const MOVE_OWNER: &str = "sync crates/builder/src/builder/run_job.rs";
const SEEN_OWNER: &str = "sync crates/index/src/overlay/layer_base_moved.rs";
const PARENT_SYNC_OWNER: &str = "recorded: level k-1's own folder synced after its own HEAD moved (SPEC rule 79)";

pub fn judge_parent_moves(run: &LineageRun) -> Vec<RuleVerdict> {
    if !run.fact("shape_levels").parse::<usize>().is_ok_and(|n| n >= 4) {
        return Vec::new();
    }
    let verdict = |row: &str, outcome: RuleOutcome, owner: &str| RuleVerdict {
        rule: 11,
        answer: format!("{}/parent-moves{row}", run.name),
        line: None,
        outcome,
        owner: owner.into(),
    };
    if !run.facts.iter().any(|(key, _)| key == "parent_moves_commit") {
        if run.facts.iter().any(|(key, _)| key == "broke") {
            return Vec::new();
        }
        return vec![verdict("", Fail("no parent-moves record".into()), MOVE_OWNER)];
    }
    let (log, parent_synced) = builder_log(run);
    let mut verdicts = vec![
        verdict("/pins", pins(run), PINS_OWNER),
        verdict("/not-seen", not_seen(run), SEEN_OWNER),
        verdict("/builder-log", log, MOVE_OWNER),
    ];
    if parent_synced {
        verdicts.push(verdict("/parent-sync", Pass, PARENT_SYNC_OWNER));
    }
    verdicts
}

fn file<'a>(run: &'a LineageRun, name: &str) -> Option<&'a str> {
    run.parent_moves.iter().find(|(key, _)| key == name).map(|(_, text)| text.as_str())
}

fn pins(run: &LineageRun) -> RuleOutcome {
    let (before, after) = match (file(run, "pins-before.txt"), file(run, "pins-after.txt")) {
        (Some(before), Some(after)) => (index_state_pins(before), index_state_pins(after)),
        (None, _) => return Fail("no pins-before.txt".into()),
        (_, None) => return Fail("no pins-after.txt".into()),
    };
    match (before, after) {
        (Err(e), _) => Fail(format!("before: {e}")),
        (_, Err(e)) => Fail(format!("after: {e}")),
        (Ok(before), Ok(after)) if before == after => Pass,
        (Ok(before), Ok(after)) => {
            Fail(format!("pins moved: before {} / after {}", before.join(", "), after.join(", ")))
        }
    }
}

fn not_seen(run: &LineageRun) -> RuleOutcome {
    let symbol = run.fact("parent_moves_symbol");
    if symbol.is_empty() {
        return Fail("missing parent_moves_symbol".into());
    }
    let Some(text) = file(run, "answer.txt") else {
        return Fail("no answer.txt".into());
    };
    let answer: Value = serde_json::from_str(&split_raw(text).stdout.join("\n")).unwrap_or(Value::Null);
    let Some(results) = answer["results"].as_array() else {
        return Fail("answer has no results list".into());
    };
    if results.iter().any(|result| result["node"]["name"] == symbol) {
        return Fail(format!("level k sees {symbol}, a commit on its parent's branch"));
    }
    Pass
}

fn builder_log(run: &LineageRun) -> (RuleOutcome, bool) {
    let Some(log) = file(run, "builder.log") else {
        return (Fail("no parent-moves/builder.log copy".into()), false);
    };
    let parent = run.fact("parent_moves_parent");
    if parent.is_empty() {
        return (Fail("missing parent_moves_parent".into()), false);
    }
    let (prepare, own_syncs, faults) = graph_job_lines(log, parent);
    let wait = run.fact("parent_moves_wait");
    let outcome = match (run.fact("parent_moves_recorded"), faults.first(), prepare.len()) {
        ("yes", _, _) if !wait.is_empty() => Fail(format!("no prepare-graph job end within the bound: {wait}")),
        ("yes" | "no", Some(line), _) => Fail(format!("folder job after the parent commit: {line}")),
        ("yes", None, 1) | ("no", None, 0) => Pass,
        ("yes", None, n) => Fail(format!("{n} prepare-graph jobs after the parent commit, want 1")),
        ("no", None, n) => Fail(format!("{n} prepare-graph jobs after the parent commit, want 0")),
        _ => Fail("missing parent_moves_recorded".into()),
    };
    (outcome, !own_syncs.is_empty())
}
