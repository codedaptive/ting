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
    verdict(11, line, outcome, owner.into())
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
) -> (RuleOutcome, Option<usize>, &'static str) {
    let (ting, expected) = (
        normalise_answer(&content(ting, expected, is_status), facts.ting_root),
        normalise_answer(&content(expected, ting, is_status), facts.expected_root),
    );
    if ting == expected {
        return (RuleOutcome::Pass, None, SYNC_OWNER);
    }
    let i = ting
        .lines()
        .zip(expected.lines())
        .take_while(|(a, b)| a == b)
        .count();
    match compare_hits(&ting, &expected) {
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
                quote(&ting),
                quote(&expected)
            );
            (RuleOutcome::Fail(why), Some(i + 1), SYNC_OWNER)
        }
    }
}

fn content(raw: &str, other: &str, is_status: bool) -> String {
    let stripped = strip_index_state(raw, other, is_status);
    let Some(code) = exit_code(&stripped) else {
        return stripped;
    };
    let parts = split_raw(&stripped);
    let Some(Value::Object(mut object)) = stdout_json(&parts.stdout) else {
        return stripped;
    };
    object.remove("saved");
    let stderr = if parts.stderr.is_empty() {
        String::new()
    } else {
        format!("--- stderr ---\n{}\n", parts.stderr.join("\n"))
    };
    format!("{:#}\n{stderr}--- exit {code} ---\n", Value::Object(object))
}
