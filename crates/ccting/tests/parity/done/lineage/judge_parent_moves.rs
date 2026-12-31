use serde_json::Value;

use super::super::freshness::split_raw;
use super::super::RuleOutcome::{self, Fail, NotRun, Pass};
use super::super::{stdout_json, RuleVerdict};

use super::{graph_job_lines, index_state_pins, index_state_unread, moved_graph_job, LineageRun};

const PINS_OWNER: &str = "tools crates/tool-support/src/completeness/index_state_json.rs:18";
const STATUS_DEADLINE_OWNER: &str =
    "server crates/server-host/src/protocol/session_cli_command.rs:50";
const MOVE_OWNER: &str = "sync crates/builder/src/builder/queue_branch_moves.rs:24";
const END_OWNER: &str = "sync crates/builder/src/builder/prepare_graph_job.rs";
const RUN_JOBS_OWNER: &str = "sync crates/builder/src/builder/run_jobs.rs:86";
const SEEN_OWNER: &str = "sync crates/index/src/overlay/layer_base_moved.rs";
const PARENT_SYNC_OWNER: &str =
    "recorded: level k-1's own folder synced after its own HEAD moved (SPEC rule 79)";

pub fn judge_parent_moves(run: &LineageRun) -> Vec<RuleVerdict> {
    if !run
        .fact("shape_levels")
        .parse::<usize>()
        .is_ok_and(|n| n >= 4)
    {
        return Vec::new();
    }
    let verdict = |row: &str, outcome: RuleOutcome, owner: &str| RuleVerdict {
        rule: 11,
        answer: format!("{}/parent-moves{row}", run.name),
        line: None,
        outcome,
        owner: owner.into(),
    };
    if !run
        .facts
        .iter()
        .any(|(key, _)| key == "parent_moves_commit")
    {
        if run.facts.iter().any(|(key, _)| key == "broke") {
            return Vec::new();
        }
        return vec![verdict("", Fail("no parent-moves record".into()), MOVE_OWNER)];
    }
    let log = file(run, "builder.log");
    let recorded = run.fact("parent_moves_recorded");
    let (outcome, parent_synced) = builder_log(log, run.fact("parent_moves_parent"), recorded);
    let pins = pins(run);
    let pins_owner = match pins {
        NotRun(_) => STATUS_DEADLINE_OWNER,
        _ => PINS_OWNER,
    };
    let mut verdicts = vec![
        verdict("/pins", pins, pins_owner),
        verdict("/not-seen", not_seen(run), SEEN_OWNER),
        verdict("/builder-log", outcome, MOVE_OWNER),
    ];
    if let ("yes", Some(log)) = (recorded, log) {
        let (taken, ended_ok) = moved_graph_job(
            log,
            run.fact("parent_moves_root"),
            run.fact("parent_moves_wait"),
        );
        verdicts.push(verdict("/taken", taken, MOVE_OWNER));
        let owner = match &ended_ok {
            Fail(message) if !message.starts_with("prepare-graph job end on ") => RUN_JOBS_OWNER,
            _ => END_OWNER,
        };
        verdicts.push(verdict("/ended-ok", ended_ok, owner));
    }
    if parent_synced {
        verdicts.push(verdict("/parent-sync", Pass, PARENT_SYNC_OWNER));
    }
    verdicts
}

fn file<'a>(run: &'a LineageRun, name: &str) -> Option<&'a str> {
    run.parent_moves
        .iter()
        .find(|(key, _)| key == name)
        .map(|(_, text)| text.as_str())
}

fn pins(run: &LineageRun) -> RuleOutcome {
    let read = |raw: &str| (!index_state_unread(raw, "indexState")).then(|| index_state_pins(raw));
    let (before, after) = match (file(run, "pins-before.txt"), file(run, "pins-after.txt")) {
        (Some(before), Some(after)) => (read(before), read(after)),
        (None, _) => return Fail("no pins-before.txt".into()),
        (_, None) => return Fail("no pins-after.txt".into()),
    };
    match (before, after) {
        (Some(Err(e)), _) => Fail(format!("before: {e}")),
        (_, Some(Err(e))) => Fail(format!("after: {e}")),
        (None, _) | (_, None) => NotRun("indexState not read in time".into()),
        (Some(Ok(before)), Some(Ok(after))) if before == after => Pass,
        (Some(Ok(before)), Some(Ok(after))) => Fail(format!(
            "pins moved: before {} / after {}",
            before.join(", "),
            after.join(", ")
        )),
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
    let answer = stdout_json(&split_raw(text).stdout).unwrap_or(Value::Null);
    let Some(results) = answer["results"].as_array() else {
        return Fail("answer has no results list".into());
    };
    if results.iter().any(|result| result["node"]["name"] == symbol) {
        return Fail(format!(
            "level k sees {symbol}, a commit on its parent's branch"
        ));
    }
    Pass
}

fn builder_log(log: Option<&str>, parent: &str, recorded: &str) -> (RuleOutcome, bool) {
    let Some(log) = log else {
        return (Fail("no parent-moves/builder.log copy".into()), false);
    };
    if parent.is_empty() {
        return (Fail("missing parent_moves_parent".into()), false);
    }
    let (prepare, own_syncs, faults) = graph_job_lines(log, parent);
    let outcome = match (recorded, faults.first()) {
        ("yes" | "no", Some(line)) => Fail(format!("folder job after the parent commit: {line}")),
        ("yes", None) => Pass,
        ("no", None) if prepare.is_empty() => Pass,
        ("no", None) => Fail(format!(
            "{} prepare-graph jobs after the parent commit, want 0",
            prepare.len()
        )),
        _ => Fail("missing parent_moves_recorded".into()),
    };
    (outcome, !own_syncs.is_empty())
}
