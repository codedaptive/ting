//! Rule 50 across an affected query's two forms: the text marks the tests its JSON lists as uncertain.
use std::collections::BTreeSet;

use serde_json::Value;

use super::{answer_owner, AnswerKind};
use crate::answer_json::answer_json;
use crate::done::{RuleOutcome, RuleVerdict};
use crate::transcript_body::transcript_body;
use crate::uncertain_mark::UNCERTAIN_MARK;

/// One rule 50 verdict on the affected text answer `text_id`, against `json_text`, the JSON answer of the same query
/// (SPEC-ting-server rules 49 and 50): the text's test lines (indented by two spaces) that end with
/// `[reached only through uncertain edges]` are exactly the JSON's `uncertainTests` (none when it is left out).
/// A FAIL names the first test the two forms disagree on and how many they disagree on.
pub fn judge_affected_forms(text_id: &str, text: &str, json_text: &str) -> RuleVerdict {
    let marked: BTreeSet<&str> = transcript_body(text)
        .filter_map(|line| line.strip_prefix("  ")?.strip_suffix(UNCERTAIN_MARK)?.strip_suffix(' '))
        .collect();
    let json = answer_json(json_text);
    let uncertain: BTreeSet<&str> = json
        .as_ref()
        .and_then(|j| j.get("uncertainTests"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    let mut failures: Vec<String> = uncertain
        .difference(&marked)
        .map(|test| format!("{test} is in `uncertainTests` but not marked in the text"))
        .chain(marked.difference(&uncertain).map(|test| format!("{test} is marked in the text but not in `uncertainTests`")))
        .collect();
    if json.is_none() {
        failures.insert(0, "the JSON form is not JSON".into());
    }
    RuleVerdict {
        rule: 50,
        answer: text_id.to_string(),
        line: None,
        outcome: failures.first().map_or(RuleOutcome::Pass, |why| {
            RuleOutcome::Fail(match failures.len() {
                1 => why.clone(),
                n => format!("{why} (and {} more tests)", n - 1),
            })
        }),
        owner: answer_owner(AnswerKind::AffectedText).to_string(),
    }
}
