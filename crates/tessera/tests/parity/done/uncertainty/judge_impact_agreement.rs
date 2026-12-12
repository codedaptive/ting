//! Rule 50 on an impact JSON answer: which of its edges are marked.
use serde_json::Value;

use super::SuspectEdges;
use crate::answer_json::answer_json;
use crate::done::{RuleOutcome, RuleVerdict};

/// Where an edge's marks are decided, with suspects' own two tests (develop 7e76bcbf).
const OWNER: &str = "tools crates/tool-support/src/queries_shared/mark_edge.rs:17";
/// Rule 50's line for low confidence: the fork's cutoff for `suspects`.
const LOW_CONFIDENCE: f64 = 0.8;

pub fn judge_impact_agreement(id: &str, text: &str, suspects: Option<&SuspectEdges>) -> RuleVerdict {
    let json = answer_json(text);
    let definitions = json.as_ref().and_then(|j| j.get("definitions")).and_then(Value::as_array);
    let failures: Vec<String> = match definitions {
        None => vec!["not an impact JSON object with a `definitions` array".into()],
        Some(definitions) => definitions
            .iter()
            .flat_map(|definition| definition.get("edges").and_then(Value::as_array).into_iter().flatten())
            .filter_map(|edge| edge_failure(edge, suspects))
            .collect(),
    };
    RuleVerdict {
        rule: 50,
        answer: id.to_string(),
        line: None,
        outcome: failures.first().map_or(RuleOutcome::Pass, |why| {
            RuleOutcome::Fail(match failures.len() {
                1 => why.clone(),
                n => format!("{why} (and {} more edges)", n - 1),
            })
        }),
        owner: OWNER.to_string(),
    }
}

fn requires_name_only(kind: &str, metadata: &Value) -> bool {
    metadata["resolvedBy"] == "fuzzy"
        && (kind == "calls" || (kind == "references" && metadata["typeQualified"] == true))
}

fn edge_failure(edge: &Value, suspects: Option<&SuspectEdges>) -> Option<String> {
    let field = |key: &str| edge.get(key).and_then(Value::as_str).unwrap_or("?");
    let named = format!("edge {} → {} ({})", field("source"), field("target"), field("kind"));
    let metadata = edge.get("metadata");
    let recorded = metadata.and_then(|m| m.get("confidence")).and_then(Value::as_f64).unwrap_or(1.0);
    let marked = edge.get("nameOnly").is_some();
    let name_only = edge.get("nameOnly") == Some(&Value::Bool(true));
    let listed = suspects.map(|s| s.ids.contains(&(field("source").to_string(), field("target").to_string())));
    if listed == Some(true) && !marked {
        return Some(format!("{named}: suspects lists it, but it carries no mark"));
    }
    if metadata.is_some_and(|m| requires_name_only(field("kind"), m)) && !name_only {
        return Some(format!("{named}: bound `fuzzy`, but not `nameOnly`"));
    }
    if recorded < LOW_CONFIDENCE && !marked {
        return Some(format!("{named}: confidence {recorded} is below 0.8, but it carries no mark"));
    }
    if !marked {
        return None;
    }
    if edge.get("confidence").and_then(Value::as_f64) != Some(recorded) {
        return Some(format!("{named}: its `confidence` is not its recorded {recorded}"));
    }
    if name_only && listed == Some(false) {
        return Some(format!("{named}: `nameOnly`, but suspects does not list it"));
    }
    (!name_only && recorded >= LOW_CONFIDENCE).then(|| format!("{named}: marked, but neither name-only nor below 0.8"))
}
