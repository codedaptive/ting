//! `callers_completeness`: whether a callers answer may be missing edges.

use tool_protocol::ProjectHandle;
use std::collections::{HashMap, HashSet};

use ::shared_model::{Edge, Node};

use crate::{nodes_completeness, Completeness};
use tool_support_edges::is_candidate_edge;

/// The reasons a callers answer may be missing edges (SPEC-codegraph-server rule 46), judged by `nodes_completeness`
/// over `definitions`, every definition the answer is about across all its groups. `shown` are the callers the
/// answer prints; `edges` are call-site edges, and may hold edges of callers not shown. `name-only` counts the
/// distinct sites (source, target, kind, line, column) among `edges` from a shown caller to a definition that
/// `is_candidate_edge` marks, judged from the caller's file to the definition's, so a caller the answer cut does not
/// count. `cut_at` is the limit when the answer cut its rows (`cut-short`, "the limit of 20"). `incomplete-index` and
/// `stale` are added when the answer finishes (`Completeness::add_state`, in `one_state_text` and `one_state_json`).
/// The MCP callers answer calls it; it is public so a CLI callers form can print the same completeness line (rule 45).
pub fn callers_completeness<'a>(
    project: &dyn ProjectHandle,
    definitions: impl IntoIterator<Item = &'a Node>,
    shown: impl IntoIterator<Item = &'a Node>,
    edges: impl IntoIterator<Item = &'a Edge>,
    cut_at: Option<f64>,
) -> Completeness {
    let definitions: Vec<&Node> = definitions.into_iter().collect();
    let callers: HashMap<&str, &str> =
        shown.into_iter().map(|node| (node.id.as_str(), node.file_path.as_str())).collect();
    let targets: HashMap<&str, &str> =
        definitions.iter().map(|node| (node.id.as_str(), node.file_path.as_str())).collect();
    let mut seen = HashSet::new();
    let name_only = edges
        .into_iter()
        .filter(|edge| {
            let (Some(caller), Some(definition)) =
                (callers.get(edge.source.as_str()), targets.get(edge.target.as_str()))
            else {
                return false;
            };
            is_candidate_edge(edge.kind, edge.metadata.as_ref(), Some(caller), Some(definition))
                && seen.insert((&edge.source, &edge.target, edge.kind, edge.line, edge.column))
        })
        .count();
    let cut_words = cut_at.map(|limit| format!("the limit of {limit}"));
    nodes_completeness(project, definitions, name_only, cut_words.as_deref())
}
