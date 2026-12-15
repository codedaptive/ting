//! The CLI callers and callees JSON envelope and its definition-local result lists.

use cli_nav_support::js_slice_end;
use cli_nav_answers::cli_definition;
use super::own_call_site_lines::own_call_site_lines;
use super::relationships::relationships;
use cli_nav_traversal::{CollectedDefinition, GraphAnswer};
use ::shared_model::Node;
use ::tool_nav_json::cli_json::{cli_node, definition_node, edge_with_provenance};
use serde_json::{json, Map, Value};

/// Preserves the fork's key order and omits absent file filters and notes.
pub fn graph_json(answer: &GraphAnswer<'_>) -> Value {
    let mut result = Map::new();
    result.insert("symbol".into(), json!(answer.symbol));
    result.insert(
        "targets".into(),
        json!(answer
            .collected
            .iter()
            .flat_map(|entry| &entry.group)
            .map(|node| Value::Object(definition_node(node)))
            .collect::<Vec<_>>()),
    );
    result.insert("ambiguous".into(), json!(answer.collected.len() > 1));
    result.insert(
        "aggregation".into(),
        json!(if answer.collected.len() > 1 {
            "union"
        } else {
            "definition"
        }),
    );
    if let Some(file) = answer.file {
        result.insert("file".into(), json!(file));
    }
    result.insert("filteredOut".into(), json!(answer.filtered_out));
    if let Some(note) = &answer.note {
        result.insert("note".into(), json!(note));
    }
    result.insert(
        "definitions".into(),
        Value::Array(
            answer
                .collected
                .iter()
                .map(|entry| {
                    let mut definition = cli_definition(&entry.group);
                    append_results(&mut definition, entry, answer, true);
                    Value::Object(definition)
                })
                .collect(),
        ),
    );
    append_results(&mut result, &answer.union, answer, false);
    Value::Object(result)
}

fn append_results(
    result: &mut Map<String, Value>,
    entry: &CollectedDefinition,
    answer: &GraphAnswer<'_>,
    definition: bool,
) {
    let total = entry.nodes.len();
    let nodes = &entry.nodes[..js_slice_end(total, answer.number)];
    result.insert(
        answer.command.into(),
        Value::Array(
            nodes
                .iter()
                .map(|node| project_node(node, definition, answer, entry))
                .collect(),
        ),
    );
    if definition {
        result.insert(
            "edges".into(),
            json!(entry
                .edges
                .iter()
                .filter(|edge| {
                    let id = if answer.command == "callers" {
                        &edge.source
                    } else {
                        &edge.target
                    };
                    nodes.iter().any(|node| &node.id == id)
                })
                .map(edge_with_provenance)
                .collect::<Vec<_>>()),
        );
    }
    result.insert("total".into(), json!(total));
    result.insert("limit".into(), json!(answer.number));
    result.insert(
        "truncated".into(),
        json!(total.to_string().parse::<f64>().unwrap_or(f64::INFINITY) > answer.number),
    );
}

fn project_node(
    node: &Node,
    definition: bool,
    answer: &GraphAnswer<'_>,
    entry: &CollectedDefinition,
) -> Value {
    let mut result = Map::new();
    if definition {
        result.insert("id".into(), json!(node.id));
    }
    result.extend(cli_node(node));
    result.insert(
        "relationships".into(),
        json!(relationships(answer.command, &entry.edges, &node.id)),
    );
    result.insert(
        "lines".into(),
        json!(own_call_site_lines(answer.command, &entry.edges, &node.id)),
    );
    result.insert("recursive".into(), json!(entry.recursive.contains(&node.id)));
    Value::Object(result)
}
