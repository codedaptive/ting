//! The impact tool's JSON object as the answer the fork's impact text prints.

use super::{CollectedDefinition, GraphAnswer};
use ::shared::Node;
use serde_json::{json, Value};

/// The `impact` answer for `symbol` and `file` from the object `value` that `handle_impact` answers with `format`
/// `json`: `number` is its `depth` (NaN when absent), `filtered_out` and `note` its own. Each of its `definitions`
/// is one collected definition: the group its `definition` node, the nodes its `affected` entries, and
/// `uncertain` the ids of the entries marked `uncertainPath` (SPEC-ting-server rule 49). An entry the tools
/// would not write (a missing id, name, kind, file or start line) is left out, and so is a definition whose node is one. The
/// union stays empty: the text never reads it.
pub(super) fn impact_graph_answer<'a>(value: &Value, symbol: &'a str, file: Option<&'a str>) -> GraphAnswer<'a> {
    let collected = value["definitions"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|definition| {
            let affected = definition["affected"].as_array().into_iter().flatten();
            Some(CollectedDefinition {
                group: vec![node(&definition["definition"])?],
                nodes: affected.clone().filter_map(node).collect(),
                tests: affected.clone()
                    .filter(|entry| entry["isTest"] == true)
                    .filter_map(|entry| entry["id"].as_str().map(String::from))
                    .collect(),
                uncertain: affected
                    .filter(|entry| entry["uncertainPath"] == true)
                    .filter_map(|entry| entry["id"].as_str().map(String::from))
                    .collect(),
                ..CollectedDefinition::default()
            })
        })
        .collect();
    GraphAnswer {
        command: "impact",
        symbol,
        file,
        filtered_out: value["filteredOut"] == true,
        note: value["note"].as_str().map(String::from),
        collected,
        union: CollectedDefinition::default(),
        number: value["depth"].as_f64().unwrap_or(f64::NAN),
    }
}

/// The node an entry names: its id, name, kind, file and start line, with its qualified name and language when it
/// has them; the fields the text never reads are zero.
fn node(entry: &Value) -> Option<Node> {
    serde_json::from_value(json!({
        "id": entry["id"], "kind": entry["kind"], "name": entry["name"], "filePath": entry["filePath"],
        "startLine": entry["startLine"],
        "qualifiedName": entry["qualifiedName"].as_str().unwrap_or_default(),
        "language": entry["language"].as_str().unwrap_or("unknown"),
        "endLine": 0, "startColumn": 0, "endColumn": 0, "updatedAt": 0,
    }))
    .ok()
}
