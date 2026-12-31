//! The correct-answer checker: hand-checked facts against any tool's answer set.
use serde_json::Value;

use crate::answer_json::answer_json;
use crate::answer_key::AnswerKey;
use crate::answer_set::AnswerSet;
use crate::correct_answer::CorrectAnswer;
use crate::correct_failure::CorrectFailure;
use crate::mcp_text_entries::mcp_text_entries;

/// Every entry of `entries` that `set` does not show, in entry order (correct_answer.rs says what "show" means).
/// An entry with `under` = `mcp-text` reads its answer as MCP text (mcp_text_entries.rs) instead of JSON, so it is
/// never NotJson: NoMatch when no shown symbol carries every pair. Parity alone passes a bug both tools share; this
/// check reads one set and needs no other tool.
pub fn check_correct_answers(entries: &[CorrectAnswer], set: &AnswerSet) -> Vec<CorrectFailure> {
    entries.iter().filter_map(|e| check(e, set)).collect()
}

fn check(e: &CorrectAnswer, set: &AnswerSet) -> Option<CorrectFailure> {
    let (id, answer) = (e.id.clone(), e.answer.clone());
    let Some(text) = set.get(&e.answer) else {
        return Some(CorrectFailure::NoAnswer { id, answer });
    };
    if e.under == "mcp-text" {
        return verdict(mcp_text_entries(text).iter().any(|o| carries(o, &e.fields)), id, answer);
    }
    let Some(json) = answer_json(text) else {
        return Some(CorrectFailure::NotJson { id, answer });
    };
    let mut found = Vec::new();
    candidates(&json, &e.under, &mut found);
    verdict(found.iter().any(|o| carries(o, &e.fields)), id, answer)
}

/// None when some object carried every pair, else NoMatch.
fn verdict(matched: bool, id: String, answer: AnswerKey) -> Option<CorrectFailure> {
    (!matched).then_some(CorrectFailure::NoMatch { id, answer })
}

/// Collects the objects held under the key `under` at any depth: the key's value when it is an object, or the
/// object elements of the array that is its value. `under` = `*` collects every object.
fn candidates<'a>(v: &'a Value, under: &str, out: &mut Vec<&'a Value>) {
    match v {
        Value::Object(map) => {
            if under == "*" {
                out.push(v);
            }
            for (k, child) in map {
                if k == under {
                    match child {
                        Value::Array(items) => out.extend(items.iter().filter(|i| i.is_object())),
                        Value::Object(_) => out.push(child),
                        _ => {}
                    }
                }
                candidates(child, under, out);
            }
        }
        Value::Array(items) => items.iter().for_each(|i| candidates(i, under, out)),
        _ => {}
    }
}

/// Whether the object carries every `field=value` pair; a missing field never matches.
fn carries(object: &Value, fields: &[(String, String)]) -> bool {
    fields.iter().all(|(k, want)| match &object[k.as_str()] {
        Value::String(s) => s == want,
        Value::Null => false,
        other => other.to_string() == *want,
    })
}
