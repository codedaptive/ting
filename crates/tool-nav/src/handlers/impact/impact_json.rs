//! `impact_json`: the body of a `impact` JSON answer, the object the CLI's `impact --json` prints with the
//! edge and entry marks of SPEC-codegraph-server rule 49, built from the shared projections in `handlers::cli_json`;
//! `impact_json_answer` adds `completeness`, `indexState` and `staleFiles`.

use std::collections::HashMap;
use std::hash::Hash;

use serde_json::{json, Map, Value};

use ::graph::graph::traversal::Subgraph;
use ::shared::{Edge, Node};
use ::tool_support::queries_shared::{edge_marks_json, mark_edge};

use crate::handlers::cli_json::{cli_node, definition_node, edge_with_provenance};
use super::uncertain_entries;

/// The answer's object, keys in the CLI's order: `symbol`, `depth`, `targets` (every overload of every definition),
/// `ambiguous` and `aggregation` (`union` for several definitions, else `definition`), `file` when given,
/// `filteredOut`, `note` when given, `definitions`, then the union over every definition's radii: `nodeCount`,
/// `edgeCount` and `affected` (no ids, no edges). `groups` are the definitions, each its overloads; `radii` holds one
/// impact radius per overload, in the groups' order. Targets and each `definition` are `definition_node`s, entries
/// `cli_node`s. Per definition: `definition` (its first overload), `roots` (every overload's id), `nodeCount`,
/// `edgeCount`, `affected` (with ids) and `edges`. Radii merge as the CLI merges impact results: a node once by id at
/// its first place, an edge once by source, target and kind, the last copy kept. Each entry carries `uncertainPath`
/// (`uncertain_entries` of the radii it is listed from; rule 49), and each edge is `edge_with_provenance` (its
/// `provenance` null when unset) with, when `mark_edge` marks it, `confidence` and `nameOnly`.
pub(crate) fn impact_json(
    symbol: &str,
    depth: u32,
    file: Option<&str>,
    filtered_out: bool,
    note: Option<&str>,
    groups: &[Vec<Node>],
    radii: &[Subgraph],
) -> Map<String, Value> {
    let mut result = Map::new();
    result.insert("symbol".into(), json!(symbol));
    result.insert("depth".into(), json!(depth));
    let targets = groups.iter().flatten().map(|node| Value::Object(definition_node(node)));
    result.insert("targets".into(), targets.collect());
    result.insert("ambiguous".into(), json!(groups.len() > 1));
    result.insert("aggregation".into(), json!(if groups.len() > 1 { "union" } else { "definition" }));
    if let Some(file) = file {
        result.insert("file".into(), json!(file));
    }
    result.insert("filteredOut".into(), json!(filtered_out));
    if let Some(note) = note {
        result.insert("note".into(), json!(note));
    }
    let mut first = 0;
    let definitions = groups.iter().map(|group| {
        let own = &radii[first..first + group.len()];
        first += group.len();
        let mut definition = Map::new();
        definition.insert("definition".into(), Value::Object(definition_node(&group[0])));
        definition.insert("roots".into(), json!(group.iter().map(|node| &node.id).collect::<Vec<_>>()));
        let edges = append_results(&mut definition, own, true);
        definition.insert("edges".into(), edges.into_iter().map(|edge| edge_json(edge, own)).collect());
        Value::Object(definition)
    });
    result.insert("definitions".into(), definitions.collect());
    append_results(&mut result, radii, false);
    result
}

/// Inserts `nodeCount`, `edgeCount` and `affected` for the merged `radii`, ids on the entries when `with_id`, and
/// returns the merged edges.
fn append_results<'a>(result: &mut Map<String, Value>, radii: &'a [Subgraph], with_id: bool) -> Vec<&'a Edge> {
    let nodes = keep_last(radii.iter().flat_map(Subgraph::nodes), |node| node.id.as_str());
    let edges = keep_last(radii.iter().flat_map(|radius| &radius.edges), |edge| {
        (edge.source.as_str(), edge.target.as_str(), edge.kind)
    });
    let uncertain = uncertain_entries(radii);
    result.insert("nodeCount".into(), json!(nodes.len()));
    result.insert("edgeCount".into(), json!(edges.len()));
    let affected = nodes.iter().map(|node| {
        let mut entry = Map::new();
        if with_id {
            entry.insert("id".into(), json!(node.id));
        }
        entry.extend(cli_node(node));
        if ::shared::mark_test_entry(&node.file_path) {
            entry.insert("isTest".into(), json!(true));
        }
        entry.insert("uncertainPath".into(), json!(uncertain.contains(&node.id)));
        Value::Object(entry)
    });
    result.insert("affected".into(), affected.collect());
    edges
}

/// Each item once by `key`, at the place its key was first met, holding the last item with that key.
fn keep_last<'a, T, K: Eq + Hash>(items: impl Iterator<Item = &'a T>, key: impl Fn(&'a T) -> K) -> Vec<&'a T> {
    let mut at = HashMap::new();
    let mut kept: Vec<&T> = Vec::new();
    for item in items {
        match at.get(&key(item)) {
            Some(&place) => kept[place] = item,
            None => {
                at.insert(key(item), kept.len());
                kept.push(item);
            }
        }
    }
    kept
}

/// `edge_with_provenance`, then the edge's marks, judged from its source's file to its target's as found among
/// `radii`'s nodes.
fn edge_json(edge: &Edge, radii: &[Subgraph]) -> Value {
    let file_of = |id: &str| radii.iter().find_map(|radius| radius.get(id)).map(|node| node.file_path.as_str());
    let mut value = edge_with_provenance(edge);
    if let Value::Object(fields) = &mut value {
        let marks = mark_edge(edge.kind, edge.metadata.as_ref(), file_of(&edge.source), file_of(&edge.target));
        fields.extend(edge_marks_json(&marks).unwrap_or_default());
    }
    value
}

