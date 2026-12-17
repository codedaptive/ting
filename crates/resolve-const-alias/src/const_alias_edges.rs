//! `const_alias_edges`: the const-alias synthesis pass, the fork's `constAliasEdges` (4fdda779
//! const-alias-synthesizer.ts:256-299).

use std::collections::HashSet;

use crate::alias_target::alias_target;
use crate::aliased_paths::aliased_paths;
use crate::initializer_of::initializer_of;
use crate::is_fn_kind::is_fn_kind;
use crate::is_value::is_value;
use resolve_jsx_candidates::is_js_family;
use resolve_synthesis_graph::SynthesisGraph;
use ::resolve_base_model::context::ResolutionContext;
use ::resolve_base_resolver::JsImportResolver;
use ::shared_files::is_generated_file;
use ::shared_model::{Edge, EdgeKind, Node, NodeKind, Provenance};

/// Every TypeScript, JavaScript, TSX and JSX constant and variable, both kinds together in file path, start line and
/// id order: the fork's `iterateNodesByKindIn(['constant', 'variable'], …)` (queries.ts:1738-1748, one query `ORDER
/// BY file_path, start_line, id`). `nodes_of_kind` orders each kind that way, so the two lists are merged by it.
fn aliases(graph: &dyn SynthesisGraph) -> Vec<Node> {
    let mut nodes: Vec<Node> = [NodeKind::Constant, NodeKind::Variable]
        .into_iter()
        .flat_map(|kind| graph.nodes_of_kind(kind))
        .filter(|n| is_js_family(n.language))
        .collect();
    nodes.sort_by(|a, b| (&a.file_path, a.start_line, &a.id).cmp(&(&b.file_path, b.start_line, &b.id)));
    nodes
}

/// A module-level value that hands a function on (`export const extname = isWin ? win32.extname : posix.extname`,
/// `const $ = dom.$`) is linked to each function or value its initializer names (`aliased_paths`) that reaches a
/// real binding (`alias_target`): a heuristic `calls` edge from the value at its line, `synthesizedBy:
/// "const-alias"`, `via` the name as written and `registeredAt` `<file>:<line>`. A value in a generated file links
/// nothing. A value another one names counts only once it reaches a function, through any chain of values; a link to
/// a value that never does is dropped. Edges follow the values' file and line order, then the initializer's names.
pub fn const_alias_edges(graph: &dyn SynthesisGraph, ctx: &dyn ResolutionContext) -> Vec<Edge> {
    let imports = JsImportResolver::new();
    let mut named: Vec<(Node, Vec<(Node, String)>)> = Vec::new();
    for alias in aliases(graph) {
        let paths = initializer_of(&alias, ctx).map(|i| aliased_paths(&i)).unwrap_or_default();
        if paths.is_empty() || is_generated_file(&alias.file_path) {
            continue;
        }
        let links: Vec<(Node, String)> = paths
            .into_iter()
            .filter_map(|via| {
                alias_target(&via, &alias, ctx, &imports)
                    .filter(|t| t.id != alias.id && (is_fn_kind(t) || is_value(t)))
                    .map(|t| (t, via))
            })
            .collect();
        if !links.is_empty() {
            named.push((alias, links));
        }
    }

    let live = live_values(&named);
    named
        .iter()
        .flat_map(|(alias, links)| links.iter().map(move |(target, via)| (alias, target, via)))
        .filter(|(_, target, _)| !is_value(target) || live.contains(target.id.as_str()))
        .map(|(alias, target, via)| edge(alias, target, via))
        .collect()
}

/// The ids of the values among `named` that reach a function through any chain of values: grown until a round adds
/// none, since a value may name one that comes after it.
fn live_values(named: &[(Node, Vec<(Node, String)>)]) -> HashSet<&str> {
    let mut live: HashSet<&str> = HashSet::new();
    let mut grew = true;
    while grew {
        grew = false;
        for (alias, links) in named {
            if !live.contains(alias.id.as_str())
                && links.iter().any(|(t, _)| !is_value(t) || live.contains(t.id.as_str()))
            {
                live.insert(&alias.id);
                grew = true;
            }
        }
    }
    live
}

/// The heuristic `calls` edge from `alias` to `target` at the alias's line, with the name as written (`via`).
fn edge(alias: &Node, target: &Node, via: &str) -> Edge {
    Edge {
        source: alias.id.clone(),
        target: target.id.clone(),
        kind: EdgeKind::Calls,
        line: Some(alias.start_line),
        column: None,
        provenance: Some(Provenance::Heuristic),
        metadata: Some(serde_json::Map::from_iter([
            ("synthesizedBy".into(), "const-alias".into()),
            ("via".into(), via.into()),
            ("registeredAt".into(), format!("{}:{}", alias.file_path, alias.start_line).into()),
        ])),
    }
}
