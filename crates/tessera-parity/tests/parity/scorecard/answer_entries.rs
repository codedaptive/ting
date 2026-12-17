//! The entries one tool's answer returns, read the way the CLI writes them in JSON (`query -j` for
//! def, `callers -j`, `callees -j` and `impact -j` for callers, callees and reach), with each
//! entry's confidence and name-only mark (server spec rules 49 and 50).
use std::collections::HashMap;

use serde_json::{Map, Value};
use shared_model::EdgeKind;
use tool_support_edges::is_candidate_edge;

use crate::answer_json::answer_json;
use crate::scorecard::json_returned_entries;
use crate::scorecard::text_returned_entries;
use crate::scorecard::ReturnedEntry;

/// The entries of `text`, the answer `answer` (`def`, `callers`, `callees` or `reach`) about `id`,
/// in array order. A non-JSON answer is read by text_returned_entries. `def` keeps the `node` of
/// each search hit named exactly `id` (the hits are a top-level array, or an object's `results`);
/// the others keep the objects of every
/// `definitions[].callers`, `.callees` or `.affected` array, in definitions order then array order
/// with every occurrence kept (the top-level union arrays carry no `id`, so no edge could be joined
/// to them). `reach` leaves out each `definitions[]` element's own definition (`definition.id`),
/// unless it calls itself, and leaves out another target (`targets[].id`) unless that element has
/// an edge from it. Objects of kind `file` are left out: labels name symbols. Symbol, file and
/// line are read by json_returned_entries. An entry's own `confidence` and `nameOnly` win (rule
/// 49); otherwise they come from an edge of the same `definitions[]` element's `edges` (by `source`
/// for callers and reach, `target` for callees) with the highest `metadata.confidence`: that
/// confidence, and
/// name-only when the edge is a `calls` edge that is_candidate_edge reads as bound by name alone
/// (rule 50). Edges of other definitions are never joined to it.
pub fn answer_entries(answer: &str, id: &str, text: &str) -> Vec<ReturnedEntry> {
    let Some(json) = answer_json(text) else {
        return text_returned_entries(text);
    };
    let (occurrences, end) = match answer {
        "def" => (def_nodes(&json, id), ""),
        "callers" => (definition_objects(&json, "callers"), "source"),
        "callees" => (definition_objects(&json, "callees"), "target"),
        "reach" => (reach_objects(&json), "source"),
        _ => (Vec::new(), ""),
    };
    let mut files = HashMap::new();
    collect_files(&json, &mut files);
    occurrences
        .into_iter()
        .filter(|(object, _)| object.get("kind").and_then(Value::as_str) != Some("file"))
        .filter_map(|(object, definition)| entry(object, definition, end, &files))
        .collect()
}

/// One returned object, with the `definitions[]` element it was read from (none for a search hit).
type Occurrence<'a> = (&'a Map<String, Value>, Option<&'a Value>);

/// The search hits are the answer itself when it is an array (the fork), or its `results` when it
/// is an object (Tessera's `{"results": [...], "indexState": ...}`).
fn def_nodes<'a>(json: &'a Value, id: &str) -> Vec<Occurrence<'a>> {
    json.get("results")
        .unwrap_or(json)
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|hit| hit.get("node").and_then(Value::as_object))
        .filter(|node| node.get("name").and_then(Value::as_str) == Some(id))
        .map(|node| (node, None))
        .collect()
}

fn array_objects<'a>(json: &'a Value, field: &str) -> Vec<&'a Map<String, Value>> {
    json.get(field)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_object)
        .collect()
}

/// The objects of `field` in every `definitions[]` element, each with that element, in definitions
/// order then array order.
fn definition_objects<'a>(json: &'a Value, field: &str) -> Vec<Occurrence<'a>> {
    json.get("definitions")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .flat_map(|definition| {
            array_objects(definition, field)
                .into_iter()
                .map(move |object| (object, Some(definition)))
        })
        .collect()
}

fn reach_objects(json: &Value) -> Vec<Occurrence<'_>> {
    let targets: Vec<&Value> = array_objects(json, "targets")
        .into_iter()
        .filter_map(|t| t.get("id"))
        .collect();
    definition_objects(json, "affected")
        .into_iter()
        .filter(|(object, definition)| reach_kept(object, *definition, &targets))
        .collect()
}

/// Whether `reach` keeps `object` of `definition`'s `affected`: its own definition only when an
/// edge runs from it to itself, another target only when an edge runs from it.
fn reach_kept(object: &Map<String, Value>, definition: Option<&Value>, targets: &[&Value]) -> bool {
    let Some(id) = object.get("id") else {
        return true;
    };
    let own = definition
        .and_then(|d| d.get("definition"))
        .and_then(|d| d.get("id"))
        == Some(id);
    if !own && !targets.contains(&id) {
        return true;
    }
    definition
        .map(|d| array_objects(d, "edges"))
        .unwrap_or_default()
        .iter()
        .any(|edge| edge.get("source") == Some(id) && (!own || edge.get("target") == Some(id)))
}

/// The `filePath` of every object with an `id`, anywhere in the answer.
fn collect_files<'a>(value: &'a Value, out: &mut HashMap<&'a str, &'a str>) {
    match value {
        Value::Object(map) => {
            if let (Some(id), Some(file)) = (
                map.get("id").and_then(Value::as_str),
                map.get("filePath").and_then(Value::as_str),
            ) {
                out.entry(id).or_insert(file);
            }
            map.values().for_each(|child| collect_files(child, out));
        }
        Value::Array(items) => items.iter().for_each(|item| collect_files(item, out)),
        _ => {}
    }
}

fn entry(
    object: &Map<String, Value>,
    definition: Option<&Value>,
    end: &str,
    files: &HashMap<&str, &str>,
) -> Option<ReturnedEntry> {
    let mut found = json_returned_entries(&Value::Object(object.clone()))
        .into_iter()
        .next()?;
    let own_name_only = object.get("nameOnly").and_then(Value::as_bool);
    let edge = object
        .get("id")
        .zip(definition)
        .and_then(|(id, definition)| {
            array_objects(definition, "edges")
                .into_iter()
                .filter(|edge| edge.get(end) == Some(id))
                .reduce(higher)
        });
    if let Some(edge) = edge {
        found.confidence = found.confidence.or_else(|| edge_confidence(edge));
        found.name_only = own_name_only.unwrap_or_else(|| name_only(edge, files));
    }
    Some(found)
}

fn edge_confidence(edge: &Map<String, Value>) -> Option<f64> {
    edge.get("metadata")
        .and_then(|m| m.get("confidence"))
        .and_then(Value::as_f64)
}

/// The edge with the higher `metadata.confidence`, the first on a tie; no number ranks below any
/// number.
fn higher<'a>(
    best: &'a Map<String, Value>,
    edge: &'a Map<String, Value>,
) -> &'a Map<String, Value> {
    if edge_confidence(edge) > edge_confidence(best) {
        edge
    } else {
        best
    }
}

fn name_only(edge: &Map<String, Value>, files: &HashMap<&str, &str>) -> bool {
    let file = |end: &str| {
        edge.get(end)
            .and_then(Value::as_str)
            .and_then(|id| files.get(id).copied())
    };
    edge.get("kind").and_then(Value::as_str) == Some("calls")
        && is_candidate_edge(
            EdgeKind::Calls,
            edge.get("metadata").and_then(Value::as_object),
            file("source"),
            file("target"),
        )
}
