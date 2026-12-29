use std::collections::BTreeSet;

use serde_json::Value;

use super::super::freshness::split_raw;
use super::super::overlay::{normalise_answer, null_paths, strip_index_state, unread_in_time};
use super::super::{exit_code, stdout_json, RuleOutcome, RuleVerdict};

use super::{
    compare_hits, index_state_layers, judge_fresh_twin, lists_stale, step_stage, StepFacts,
    SYNC_OWNER,
};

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
    if let Some(outcome) = state_failure(ting, facts.levels) {
        return verdict(53, None, outcome, SYNC_OWNER.into());
    }
    let at_once = step_stage(answer).is_some_and(|(_, fresh)| !fresh);
    if at_once && facts.watch == "filesystem" {
        let why = "at-once probe not run under the filesystem watch";
        return verdict(11, None, RuleOutcome::NotRun(why.into()), SYNC_OWNER.into());
    }
    let (outcome, line, owner, parts) =
        compare_content(ting, expected, facts, answer.ends_with("/status"));
    let failed = matches!(outcome, RuleOutcome::Fail(_));
    let twin = || judge_fresh_twin(answer, ting, expected, facts.fresh_answer);
    if let Some((outcome, owner)) = failed.then(twin).flatten() {
        return verdict(11, None, outcome, with_parts(&owner, parts));
    }
    if at_once
        && failed
        && (lists_stale(ting, facts.edited_file) || pending_writes(facts.at_once_status))
    {
        return verdict(
            11,
            None,
            RuleOutcome::Pass,
            with_parts(&format!("not reconciled in time: {SYNC_OWNER}"), parts),
        );
    }
    verdict(11, line, outcome, with_parts(owner, parts))
}

fn answer_json(raw: &str) -> Value {
    stdout_json(&split_raw(raw).stdout).unwrap_or_default()
}

fn state_failure(ting: &str, levels: usize) -> Option<RuleOutcome> {
    if answer_json(ting)["notReadInTime"]
        .as_array()
        .is_some_and(|parts| parts.iter().any(|part| part == "indexState"))
    {
        return Some(RuleOutcome::NotRun("indexState not read in time".into()));
    }
    index_state_layers(ting, levels).err().map(RuleOutcome::Fail)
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
) -> (RuleOutcome, Option<usize>, &'static str, BTreeSet<String>) {
    let [actual, reference] = [ting, expected].map(answer_json);
    let mut parts = unread_in_time([actual.get("notReadInTime"), reference.get("notReadInTime")]);
    let paths = if reference["notReadInTime"].is_array() {
        null_paths(&actual, &reference)
    } else {
        Vec::new()
    };
    parts.extend(paths.iter().map(|path| path.join(".")));
    let layered = facts.levels > 1;
    let (outcome, line, owner) = compare_lines(
        &normalise_answer(&content(ting, expected, is_status, layered, &paths), facts.ting_root),
        &normalise_answer(&content(expected, ting, is_status, layered, &[]), facts.expected_root),
    );
    (outcome, line, owner, parts)
}

fn with_parts(owner: &str, parts: BTreeSet<String>) -> String {
    if parts.is_empty() {
        return owner.to_owned();
    }
    format!(
        "not judged: {}; {owner}",
        parts.into_iter().collect::<Vec<_>>().join(", ")
    )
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

fn content(raw: &str, other: &str, is_status: bool, layered: bool, paths: &[Vec<String>]) -> String {
    let stripped = strip_index_state(raw, other, is_status, layered);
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
        if let Some(field) = path.iter().try_fold(&mut stdout, |node, key| {
            if node.is_array() {
                node.get_mut(key.parse::<usize>().ok()?)
            } else {
                node.get_mut(key)
            }
        }) {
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
