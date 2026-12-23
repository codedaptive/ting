use serde_json::Value;

use crate::done::overlay::{normalise_answer, strip_index_state};
use crate::done::{RuleOutcome, RuleVerdict};

use super::{compare_hits, exit_code, SYNC_OWNER};

const SEARCH_OWNER: &str = "tools crates/search/src/search/rank/search_nodes_on_catalog.rs:75";

pub fn judge_step(answer: &str, ting: &str, expected: &str, ting_root: &str, expected_root: &str) -> RuleVerdict {
    let mut verdict = RuleVerdict {
        rule: 11,
        answer: answer.to_owned(),
        line: None,
        outcome: RuleOutcome::Pass,
        owner: SYNC_OWNER.into(),
    };
    for (side, raw) in [("ting", ting), ("expected", expected)] {
        verdict.outcome = match exit_code(raw) {
            Some("0") => continue,
            Some(code) => RuleOutcome::Fail(format!("{side} exit {code}")),
            None if raw.is_empty() => RuleOutcome::Fail(format!("no {side} answer")),
            None => RuleOutcome::Fail(format!("{side} has no exit line")),
        };
        return verdict;
    }
    let ting = normalise_answer(&content(ting), ting_root);
    let expected = normalise_answer(&content(expected), expected_root);
    let quote = |line: &str| line.chars().take(160).collect::<String>();
    if ting != expected {
        let i = ting.lines().zip(expected.lines()).take_while(|(a, b)| a == b).count();
        if let Some(outcome) = compare_hits(&ting, &expected) {
            verdict.owner = SEARCH_OWNER.into();
            verdict.line = matches!(outcome, RuleOutcome::Fail(_)).then_some(i + 1);
            verdict.outcome = outcome;
            return verdict;
        }
        let left = quote(ting.lines().nth(i).unwrap_or("<end>"));
        let right = quote(expected.lines().nth(i).unwrap_or("<end>"));
        verdict.line = Some(i + 1);
        verdict.outcome = RuleOutcome::Fail(format!("line {}: ting {left} / expected {right}", i + 1));
    }
    verdict
}

pub(super) fn split_trailer(answer: &str) -> (&str, &str) {
    let end = answer.find("\n--- stderr ---\n").or_else(|| answer.rfind("\n--- exit "));
    answer.split_at(end.unwrap_or(answer.len()))
}

fn content(raw: &str) -> String {
    let stripped = strip_index_state(raw);
    let (stdout, trailer) = split_trailer(&stripped);
    if trailer.is_empty() {
        return stripped;
    }
    let Ok(Value::Object(mut object)) = serde_json::from_str(stdout) else { return stripped };
    object.remove("saved");
    format!("{:#}{trailer}", Value::Object(object))
}
