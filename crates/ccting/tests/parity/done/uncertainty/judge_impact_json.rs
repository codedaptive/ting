//! Rule 49 on an impact JSON answer: its edges' marks and its entries' `uncertainPath`.
use serde_json::Value;

use super::impact_uncertain_ids;
use crate::answer_json::answer_json;
use crate::done::{RuleOutcome, RuleVerdict};

/// Where impact's JSON adds an edge's marks, and where it works out which entries get `uncertainPath` (develop
/// 7e76bcbf).
const EDGE_OWNER: &str = "tools crates/tool-nav/src/handlers/impact/impact_json.rs:112";
const ENTRY_OWNER: &str = "tools crates/tool-nav/src/handlers/impact/uncertain_entries.rs:14";

/// Two rule 49 verdicts on the impact JSON answer `id` (SPEC-ting-server rule 49). Edges: each edge of each
/// definition carries `confidence` (a number) and `nameOnly` (a bool) together, or neither. Entries: each entry, at
/// the top and in each definition, carries `uncertainPath` as a bool, and in each definition it is true exactly for
/// the entries the definition's roots reach only through marked edges (impact_uncertain_ids). A stdout that is not
/// a JSON object with a `definitions` array fails both.
pub fn judge_impact_json(id: &str, text: &str) -> Vec<RuleVerdict> {
    let json = answer_json(text);
    let Some(definitions) = json.as_ref().and_then(|j| j.get("definitions")).and_then(Value::as_array) else {
        let why = "not an impact JSON object with a `definitions` array";
        return vec![verdict(id, Some(why.into()), EDGE_OWNER), verdict(id, Some(why.into()), ENTRY_OWNER)];
    };
    let edge_failure = definitions
        .iter()
        .flat_map(|definition| definition.get("edges").and_then(Value::as_array).into_iter().flatten())
        .find_map(edge_marks_failure);
    let tops = json.as_ref().and_then(|j| j.get("affected")).and_then(Value::as_array).into_iter().flatten();
    let entries = definitions
        .iter()
        .flat_map(|definition| definition.get("affected").and_then(Value::as_array).into_iter().flatten());
    let entry_failure = tops
        .chain(entries)
        .find(|entry| !entry.get("uncertainPath").is_some_and(Value::is_boolean))
        .map(|entry| format!("entry {} carries no boolean `uncertainPath`", name(entry)))
        .or_else(|| definitions.iter().find_map(uncertain_path_failure));
    vec![verdict(id, edge_failure, EDGE_OWNER), verdict(id, entry_failure, ENTRY_OWNER)]
}

/// Why one edge's marks are not rule 49's JSON form.
fn edge_marks_failure(edge: &Value) -> Option<String> {
    match (edge.get("confidence"), edge.get("nameOnly")) {
        (None, None) | (Some(Value::Number(_)), Some(Value::Bool(_))) => None,
        _ => Some(format!(
            "edge {} → {} does not carry a numeric `confidence` and a boolean `nameOnly` together",
            field(edge, "source"),
            field(edge, "target")
        )),
    }
}

/// Why a definition's `uncertainPath` entries differ from those its marked edges give.
fn uncertain_path_failure(definition: &Value) -> Option<String> {
    let Some(expected) = impact_uncertain_ids(definition) else {
        return Some("a definition lacks its `roots`, `edges` or `affected`".into());
    };
    let mut entries = definition.get("affected").and_then(Value::as_array).into_iter().flatten();
    entries.find_map(|entry| {
        let marked = entry.get("uncertainPath") == Some(&Value::Bool(true));
        match (marked, expected.contains(field(entry, "id"))) {
            (true, false) => Some(format!("entry {} is marked `uncertainPath` but an unmarked path reaches it", name(entry))),
            (false, true) => Some(format!("entry {} is reached only through marked edges but not marked", name(entry))),
            _ => None,
        }
    })
}

fn field<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or("?")
}

/// `name:startLine` of an entry, as its text form shows it.
fn name(entry: &Value) -> String {
    format!("{}:{}", field(entry, "name"), entry.get("startLine").and_then(Value::as_u64).unwrap_or(0))
}

fn verdict(id: &str, failure: Option<String>, owner: &str) -> RuleVerdict {
    RuleVerdict { rule: 49, answer: id.to_string(), line: None, outcome: failure.map_or(RuleOutcome::Pass, RuleOutcome::Fail), owner: owner.to_string() }
}
