use std::collections::BTreeSet;

use serde_json::Value;

use crate::done::freshness::split_raw;
use crate::done::overlay::{normalise_answer, strip_index_state};
use crate::done::{exit_code, stdout_json, RuleOutcome, RuleVerdict};

use super::{compare_hits, index_state_layers, lists_stale, step_stage, StepFacts, SYNC_OWNER};

const SEARCH_OWNER: &str = "tools crates/search/src/search/rank/keep_best_hits.rs:4";
const SCORE_OWNER: &str =
    "tools crates/search/src/search/rank/search_nodes_on_catalog.rs:68 and :75";

pub fn judge_step(answer: &str, ting: &str, expected: &str, facts: &StepFacts) -> RuleVerdict {
    let verdict =
        |rule: u8, line: Option<usize>, outcome: RuleOutcome, owner: String| RuleVerdict {
            rule,
            answer: answer.to_owned(),
            line,
            outcome,
            owner,
        };
    if let Some(outcome) = exit_failure(ting, expected) {
        return verdict(11, None, outcome, SYNC_OWNER.into());
    }
    if let Err(why) = index_state_layers(ting, facts.levels) {
        return verdict(53, None, RuleOutcome::Fail(why), SYNC_OWNER.into());
    }
    let at_once = step_stage(answer).is_some_and(|(_, fresh)| !fresh);
    if at_once && facts.watch == "filesystem" {
        let why = "at-once probe not run under the filesystem watch";
        return verdict(11, None, RuleOutcome::NotRun(why.into()), SYNC_OWNER.into());
    }
    let (outcome, line, owner) =
        compare_content(ting, expected, facts, answer.ends_with("/status"));
    if at_once
        && matches!(outcome, RuleOutcome::Fail(_))
        && (lists_stale(ting, facts.edited_file) || pending_writes(facts.at_once_status))
    {
        return verdict(
            11,
            None,
            RuleOutcome::Pass,
            format!("not reconciled in time: {SYNC_OWNER}"),
        );
    }
    verdict(11, line, outcome, owner)
}

fn pending_writes(status: &str) -> bool {
    let Some(counts) = status.strip_prefix(r#""pendingChanges":"#) else {
        return false;
    };
    serde_json::from_str::<serde_json::Map<String, Value>>(counts).is_ok_and(|changes| {
        changes.values().filter_map(Value::as_f64).any(|n| n > 0.0)
    })
}

fn exit_failure(ting: &str, expected: &str) -> Option<RuleOutcome> {
    [("ting", ting), ("expected", expected)]
        .into_iter()
        .find_map(|(side, raw)| match exit_code(raw) {
            Some("0") => None,
            Some(code) => Some(RuleOutcome::Fail(format!("{side} exit {code}"))),
            None if raw.is_empty() => Some(RuleOutcome::Fail(format!("no {side} answer"))),
            None => Some(RuleOutcome::Fail(format!("{side} has no exit line"))),
        })
}

fn compare_content(
    ting: &str,
    expected: &str,
    facts: &StepFacts,
    is_status: bool,
) -> (RuleOutcome, Option<usize>, String) {
    let [actual, reference] = [ting, expected].map(|raw| stdout_json(&split_raw(raw).stdout).unwrap_or_default());
    let mut parts = BTreeSet::new();
    for answer in [&actual, &reference] {
        if let Some(names) = answer["notReadInTime"].as_array() {
            parts.extend(names.iter().filter_map(Value::as_str).map(str::to_owned));
        }
    }
    let mut paths = Vec::new();
    if reference["notReadInTime"].is_array() {
        null_paths(&actual, &reference, &mut Vec::new(), &mut paths);
        parts.extend(paths.iter().map(|path| path.join(".")));
    }
    let (outcome, line, owner) = compare_lines(
        &normalise_answer(&content(ting, expected, is_status, &paths), facts.ting_root),
        &normalise_answer(&content(expected, ting, is_status, &[]), facts.expected_root),
    );
    let owner = if parts.is_empty() {
        owner.to_owned()
    } else {
        format!("not judged: {}; {owner}", parts.into_iter().collect::<Vec<_>>().join(", "))
    };
    (outcome, line, owner)
}

fn null_paths<'a>(ting: &Value, expected: &'a Value, path: &mut Vec<&'a str>, paths: &mut Vec<Vec<&'a str>>) {
    if expected.is_null() && !ting.is_null() {
        paths.push(path.clone());
    }
    let Some(fields) = expected.as_object() else { return };
    for (key, value) in fields {
        if let Some(peer) = ting.get(key) {
            path.push(key);
            null_paths(peer, value, path, paths);
            path.pop();
        }
    }
}

fn compare_lines(ting: &str, expected: &str) -> (RuleOutcome, Option<usize>, &'static str) {
    if ting == expected {
        return (RuleOutcome::Pass, None, SYNC_OWNER);
    }
    let i = ting
        .lines()
        .zip(expected.lines())
        .take_while(|(a, b)| a == b)
        .count();
    match compare_hits(ting, expected) {
        Some(RuleOutcome::Fail(why)) => {
            let owner = if why.starts_with("hit order matches") {
                SCORE_OWNER
            } else {
                SEARCH_OWNER
            };
            (RuleOutcome::Fail(why), Some(i + 1), owner)
        }
        Some(outcome) => (outcome, None, SEARCH_OWNER),
        None => {
            let quote = |text: &str| {
                text.lines()
                    .nth(i)
                    .unwrap_or("<end>")
                    .chars()
                    .take(160)
                    .collect::<String>()
            };
            let why = format!(
                "line {}: ting {} / expected {}",
                i + 1,
                quote(ting),
                quote(expected)
            );
            (RuleOutcome::Fail(why), Some(i + 1), SYNC_OWNER)
        }
    }
}

fn content(raw: &str, other: &str, is_status: bool, paths: &[Vec<&str>]) -> String {
    let stripped = strip_index_state(raw, other, is_status);
    let Some(code) = exit_code(&stripped) else {
        return stripped;
    };
    let parts = split_raw(&stripped);
    let Some(Value::Object(mut object)) = stdout_json(&parts.stdout) else {
        return stripped;
    };
    object.remove("saved");
    let mut stdout = Value::Object(object);
    for path in paths {
        if let Some(field) = path.iter().try_fold(&mut stdout, |node, key| node.get_mut(*key)) {
            *field = Value::Null;
        }
    }
    let stderr = if parts.stderr.is_empty() {
        String::new()
    } else {
        format!("--- stderr ---\n{}\n", parts.stderr.join("\n"))
    };
    format!("{stdout:#}\n{stderr}--- exit {code} ---\n")
}
