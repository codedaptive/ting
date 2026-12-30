use serde_json::Value;

use super::{judge_command, CommandRow, RoutingEvidence, SideRun};
use crate::done::{RuleOutcome, RuleVerdict};

pub fn judge_routing(
    row: &CommandRow,
    plain: (&SideRun, &RoutingEvidence),
    sandboxed: (&SideRun, &RoutingEvidence),
) -> RuleVerdict {
    let verdict = judge_command(row, plain.0, sandboxed.0);
    if verdict.outcome != RuleOutcome::Pass {
        return verdict;
    }
    match side_failure(&row.word, "plain", plain).or_else(|| side_failure(&row.word, "sandboxed", sandboxed)) {
        Some(why) => RuleVerdict { outcome: RuleOutcome::Fail(why), ..verdict },
        None => verdict,
    }
}

fn side_failure(word: &str, side: &str, (run, evidence): (&SideRun, &RoutingEvidence)) -> Option<String> {
    if evidence.before.lines().all(|line| line.trim().is_empty()) {
        return Some(format!("the {side} {word} run hashed no index file, so nothing shows it left the index alone"));
    }
    if evidence.before != evidence.after {
        return Some(format!(
            "the fixture's index files hash differently after the {side} {word} run: it opened the index itself"
        ));
    }
    match word {
        "builder" => builder_failure(side, run, evidence.lock.as_deref()),
        "worker" => worker_failure(side, run),
        _ => None,
    }
}

fn worker_failure(side: &str, run: &SideRun) -> Option<String> {
    let first = run.stderr.lines().next().unwrap_or("");
    (run.code != 0)
        .then(|| format!("the {side} worker exited {}, where a routed worker exits 0 on an empty stdin: {first}", run.code))
}

fn builder_failure(side: &str, run: &SideRun, lock: Option<&str>) -> Option<String> {
    let Some(ready) = run.stdout.lines().find_map(ready_pid) else {
        return Some(format!("the {side} builder printed no ready line naming its pid"));
    };
    let Some(locked) = lock.and_then(|text| pid(&serde_json::from_str::<Value>(text).ok()?)) else {
        return Some(format!("builder.pid was not sampled naming a pid while the {side} builder ran"));
    };
    (ready != locked)
        .then(|| format!("the {side} builder's ready line names pid {ready}, but builder.pid names {locked}"))
}

fn ready_pid(line: &str) -> Option<u64> {
    let value: Value = serde_json::from_str(line).ok()?;
    if value.get("op").and_then(Value::as_str) != Some("ready") {
        return None;
    }
    pid(&value)
}

fn pid(value: &Value) -> Option<u64> {
    value.get("pid")?.as_u64()
}
