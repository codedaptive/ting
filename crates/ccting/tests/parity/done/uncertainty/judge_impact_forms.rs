//! Rule 50 across an impact query's two forms: the text marks the entries its JSON marks.
use std::collections::HashMap;

use serde_json::Value;

use super::{answer_owner, AnswerKind};
use crate::answer_json::answer_json;
use crate::done::{RuleOutcome, RuleVerdict};
use crate::transcript_body::transcript_body;
use crate::uncertain_mark::UNCERTAIN_MARK;

/// One rule 50 verdict on the impact text answer `text_id` of `kind`, against `json_text`, the JSON answer of the
/// same query (SPEC-ting-server rules 49 and 50): every entry `name:line` (`name` alone at line 0) both forms
/// show carries `[reached only through uncertain edges]` in the text exactly when its JSON entry (the top-level
/// `affected`) has `uncertainPath` true. An entry shown both marked and unmarked within one form (two symbols of one
/// name and line) is not compared. A FAIL names the first disagreeing entry and how many disagree.
pub fn judge_impact_forms(text_id: &str, kind: AnswerKind, text: &str, json_text: &str) -> RuleVerdict {
    let mut shown: HashMap<String, Vec<bool>> = HashMap::new();
    for line in transcript_body(text) {
        for entry in line.split(", ") {
            let marked = entry.ends_with(UNCERTAIN_MARK);
            let entry = entry.trim_end_matches(UNCERTAIN_MARK).trim_end();
            if let Some(key) = entry.split_whitespace().last() {
                shown.entry(key.to_string()).or_default().push(marked);
            }
        }
    }
    let json = answer_json(json_text);
    let mut listed: HashMap<String, Vec<bool>> = HashMap::new();
    for entry in json.as_ref().and_then(|j| j.get("affected")).and_then(Value::as_array).into_iter().flatten() {
        let name = entry.get("name").and_then(Value::as_str).unwrap_or("?");
        let key = match entry.get("startLine").and_then(Value::as_u64).unwrap_or(0) {
            0 => name.to_string(),
            line => format!("{name}:{line}"),
        };
        listed.entry(key).or_default().push(entry.get("uncertainPath") == Some(&Value::Bool(true)));
    }
    let one = |marks: &Vec<bool>| marks.iter().all(|m| *m == marks[0]).then_some(marks[0]);
    let mut failures: Vec<String> = listed
        .iter()
        .filter_map(|(key, json_marks)| {
            let (in_json, in_text) = (one(json_marks)?, one(shown.get(key)?)?);
            (in_json != in_text).then(|| match in_json {
                true => format!("{key} has `uncertainPath` true in the JSON but no mark in the text"),
                false => format!("{key} is marked in the text but has `uncertainPath` false in the JSON"),
            })
        })
        .collect();
    failures.sort();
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
                n => format!("{why} (and {} more entries)", n - 1),
            })
        }),
        owner: answer_owner(kind).to_string(),
    }
}
