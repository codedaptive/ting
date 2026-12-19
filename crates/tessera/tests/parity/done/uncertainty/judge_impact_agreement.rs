use std::collections::HashMap;

use serde_json::Value;
use tool_support::queries_shared::DECLARED_INSTANCE_CONFIDENCE;

use super::SuspectEdges;
use crate::answer_json::answer_json;
use crate::done::{RuleOutcome, RuleVerdict};

const OWNER: &str = "tools crates/tool-support/src/queries_shared/mark_edge.rs:17";
const LOW_CONFIDENCE: f64 = 0.8;

pub fn judge_impact_agreement(id: &str, text: &str, suspects: Option<&SuspectEdges>) -> RuleVerdict {
    let json = answer_json(text).unwrap_or_default();
    let files = crate::scorecard::node_files(&json);
    let failures: Vec<String> = match json.get("definitions").and_then(Value::as_array) {
        None => vec!["not an impact JSON object with a `definitions` array".into()],
        Some(definitions) => definitions
            .iter()
            .flat_map(|definition| definition.get("edges").and_then(Value::as_array).into_iter().flatten())
            .filter_map(|edge| edge_failure(edge, suspects, &files))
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

fn requires_name_only(edge: &Value, method: &str, files: &HashMap<&str, &str>) -> bool {
    match (edge["kind"].as_str(), method) {
        (Some("contains" | "exports"), _) => false,
        (_, "fuzzy") | (Some("imports"), "exact-match") => true,
        (_, "exact-match" | "function-ref") => {
            let file = |key: &str| edge[key].as_str().and_then(|id| files.get(id));
            !matches!((file("source"), file("target")), (Some(a), Some(b)) if a == b)
        }
        (_, "instance-method") => match &edge["metadata"]["confidence"] {
            Value::Bool(false) => true,
            value => value.as_f64().unwrap_or(1.0) < DECLARED_INSTANCE_CONFIDENCE,
        },
        _ => false,
    }
}

fn edge_failure(edge: &Value, suspects: Option<&SuspectEdges>, files: &HashMap<&str, &str>) -> Option<String> {
    let field = |key: &str| edge.get(key).and_then(Value::as_str).unwrap_or("?");
    let kind = field("kind");
    let named = format!("edge {} → {} ({kind})", field("source"), field("target"));
    let method = edge["metadata"]["resolvedBy"].as_str().unwrap_or_default();
    let recorded = edge["metadata"]["confidence"].as_f64().unwrap_or(1.0);
    let marked = edge.get("nameOnly").is_some();
    let name_only = edge.get("nameOnly") == Some(&Value::Bool(true));
    let listed = suspects
        .filter(|_| match kind {
            "calls" => true,
            "references" => edge["metadata"]["typeQualified"].as_bool() != Some(true),
            _ => false,
        })
        .map(|s| s.ids.contains(&(field("source").to_string(), field("target").to_string())));
    if listed == Some(true) && !marked {
        return Some(format!("{named}: suspects lists it, but it carries no mark"));
    }
    let required = requires_name_only(edge, method, files);
    if !name_only && required {
        return Some(format!("{named}: bound `{method}`, but not `nameOnly`"));
    }
    if !marked {
        return (recorded < LOW_CONFIDENCE)
            .then(|| format!("{named}: confidence {recorded} is below 0.8, but it carries no mark"));
    }
    if edge.get("confidence").and_then(Value::as_f64) != Some(recorded) {
        return Some(format!("{named}: its `confidence` is not its recorded {recorded}"));
    }
    if name_only {
        return name_only_failure(kind, &named, listed).or_else(|| {
            (!required).then(|| format!("{named}: `nameOnly`, but rule 50 does not name a `{method}` {kind} edge"))
        });
    }
    (recorded >= LOW_CONFIDENCE).then(|| format!("{named}: marked, but neither name-only nor below 0.8"))
}

fn name_only_failure(kind: &str, named: &str, listed: Option<bool>) -> Option<String> {
    match kind {
        "contains" | "exports" => Some(format!("{named}: `nameOnly` on a {kind} edge")),
        "calls" if listed == Some(false) => {
            Some(format!("{named}: `nameOnly`, but suspects does not list it"))
        }
        _ => None,
    }
}
