//! `callers_json`: the body of a `callers` JSON answer, the object the CLI's `callers --json` prints, built
//! from the shared projections in `handlers::cli_json`; `callers_json_answer` adds `completeness`, `indexState` and `staleFiles` (SPEC-codegraph-server rules 45 and 53).

use serde_json::{json, Map, Value};

use ::graph::graph::call_sites::call_site_lines;
use ::shared::Edge;

use tool_nav_json::cli_json::{cli_node, definition_node, edge_with_provenance};
use super::caller_rows::CallerRows;

/// The answer's object, keys in the CLI's order: `symbol`, `targets` (every overload of every definition),
/// `ambiguous` and `aggregation` (`union` for several definitions, else `definition`), `file` when given,
/// `filteredOut`, `note` when given, `definitions`, then the union's `callers` (no ids), `total`, `limit` and
/// `truncated`. Targets and each `definition` are `definition_node`s, callers `cli_node`s. Per definition
/// (`collected`, one per group): `definition` (its first overload), `roots` (every overload's id), `callers` (with
/// ids), `edges` (those from a listed caller, each `edge_with_provenance`, its `provenance` null when unset; no
/// confidence marks, which SPEC-codegraph-server rule 49 gives only explore, impact and affected), `total`, `limit`
/// and `truncated`. A list holds the first `floor(limit)` callers; `total` counts them all and `truncated`
/// says `total` exceeds `limit`. Each caller carries `relationships` (its edges' distinct kinds, first seen first),
/// `lines` (its call-site lines) and `recursive`.
pub(crate) fn callers_json(
    symbol: &str,
    file: Option<&str>,
    filtered_out: bool,
    note: Option<&str>,
    collected: &[CallerRows],
    union: &CallerRows,
    limit: f64,
) -> Map<String, Value> {
    let mut result = Map::new();
    result.insert("symbol".into(), json!(symbol));
    let targets = collected.iter().flat_map(|rows| &rows.group).map(|node| Value::Object(definition_node(node)));
    result.insert("targets".into(), targets.collect());
    result.insert("ambiguous".into(), json!(collected.len() > 1));
    result.insert("aggregation".into(), json!(if collected.len() > 1 { "union" } else { "definition" }));
    if let Some(file) = file {
        result.insert("file".into(), json!(file));
    }
    result.insert("filteredOut".into(), json!(filtered_out));
    if let Some(note) = note {
        result.insert("note".into(), json!(note));
    }
    let definitions = collected.iter().map(|rows| {
        let mut definition = Map::new();
        definition.insert("definition".into(), Value::Object(definition_node(&rows.group[0])));
        definition.insert("roots".into(), json!(rows.group.iter().map(|node| &node.id).collect::<Vec<_>>()));
        append_callers(&mut definition, rows, limit, true);
        Value::Object(definition)
    });
    result.insert("definitions".into(), definitions.collect());
    append_callers(&mut result, union, limit, false);
    result
}

/// Inserts `callers` (ids on the entries when `per_definition`), then for a definition its `edges`, then `total`,
/// `limit` and `truncated`.
fn append_callers(result: &mut Map<String, Value>, rows: &CallerRows, limit: f64, per_definition: bool) {
    let total = rows.nodes.len();
    let shown = &rows.nodes[..shown_count(total, limit)];
    let callers = shown.iter().map(|node| {
        let mut entry = Map::new();
        if per_definition {
            entry.insert("id".into(), json!(node.id));
        }
        entry.extend(cli_node(node));
        let own: Vec<Edge> = rows.edges.iter().filter(|edge| edge.source == node.id).cloned().collect();
        let mut kinds = Vec::new();
        for edge in &own {
            if !kinds.contains(&edge.kind) {
                kinds.push(edge.kind);
            }
        }
        entry.insert("relationships".into(), json!(kinds));
        entry.insert("lines".into(), json!(call_site_lines(&own)));
        entry.insert("recursive".into(), json!(rows.recursive.contains(&node.id)));
        Value::Object(entry)
    });
    result.insert("callers".into(), callers.collect());
    if per_definition {
        let edges = rows.edges.iter().filter(|edge| shown.iter().any(|node| node.id == edge.source));
        result.insert("edges".into(), edges.map(edge_with_provenance).collect());
    }
    result.insert("total".into(), json!(total));
    result.insert("limit".into(), limit_json(limit));
    result.insert("truncated".into(), json!(total as f64 > limit));
}

/// How many of `total` callers a list shows: the whole part of `limit`, at most `total`.
fn shown_count(total: usize, limit: f64) -> usize {
    // A float-to-int `as` saturates: a negative or NaN limit shows none.
    (limit.floor() as usize).min(total)
}

/// `limit` as JavaScript prints a number: a whole limit as an integer (20, not 20.0), any other as the float.
fn limit_json(limit: f64) -> Value {
    if limit.fract() == 0.0 && limit.abs() < 9e15 {
        // Exact: a whole f64 below 2^53 converts to i64 without loss.
        json!(limit as i64)
    } else {
        json!(limit)
    }
}
