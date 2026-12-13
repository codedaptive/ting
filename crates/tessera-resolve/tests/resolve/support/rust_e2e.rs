//! Rust read-backs of an indexed project (`e2e::Graph`), the shapes the fork's rust-* tests assert (`targetsOf`,
//! `callsFrom`, `describeEdges`, `referencers` …), on one walk: the edges out of (or into) the nodes a test picks.
//! Sorted where the fork's store order is not the point.

use ::shared_model::Edge;
use ::shared_model::EdgeKind;
use ::shared_model::Node;
use ::shared_model::NodeKind;

use super::e2e::Graph;

/// A node as the fork's Rust tests write it: `kind qualifiedName file:line`.
pub fn kind_qn_at(n: &Node) -> String {
    format!(
        "{} {} {}:{}",
        n.kind.as_str(),
        n.qualified_name,
        n.file_path,
        n.start_line
    )
}

impl Graph {
    fn by_id(&self, id: &str) -> Option<&Node> {
        self.nodes().iter().find(|n| n.id == id)
    }

    /// The edges of `kinds` (every kind but `contains` when empty) out of the nodes `from` picks, each with its target,
    /// in the order they were made.
    pub fn out_of(&self, from: impl Fn(&Node) -> bool, kinds: &[EdgeKind]) -> Vec<(&Edge, &Node)> {
        let wanted = |k: EdgeKind| {
            if kinds.is_empty() {
                k != EdgeKind::Contains
            } else {
                kinds.contains(&k)
            }
        };
        self.all_edges()
            .iter()
            .filter(|e| wanted(e.kind) && self.by_id(&e.source).is_some_and(&from))
            .filter_map(|e| Some((e, self.by_id(&e.target)?)))
            .collect()
    }

    /// The edges of `kinds` into the node `id`, each with its source.
    pub fn into_node(&self, id: &str, kinds: &[EdgeKind]) -> Vec<(&Edge, &Node)> {
        self.all_edges()
            .iter()
            .filter(|e| e.target == id && kinds.contains(&e.kind))
            .filter_map(|e| Some((e, self.by_id(&e.source)?)))
            .collect()
    }

    /// The node of `file` named `name`: a function or method if there is one, else the first.
    pub fn node_in(&self, file: &str, name: &str) -> &Node {
        let named = || {
            self.nodes()
                .iter()
                .filter(|n| n.file_path == file && n.name == name)
        };
        named()
            .find(|n| matches!(n.kind, NodeKind::Function | NodeKind::Method))
            .or_else(|| named().next())
            .unwrap_or_else(|| panic!("no {name} in {file}"))
    }

    /// `file@line` of each target named `name` of an edge of `kinds` out of any node of `file`, once each, sorted (the
    /// fork's `targetsOf`).
    pub fn targets_of(&self, file: &str, name: &str, kinds: &[EdgeKind]) -> Vec<String> {
        let mut out: Vec<String> = self
            .out_of(|n| n.file_path == file, kinds)
            .into_iter()
            .filter(|(_, t)| t.name == name)
            .map(|(_, t)| format!("{}@{}", t.file_path, t.start_line))
            .collect();
        out.sort();
        out.dedup();
        out
    }

    /// `kind qualifiedName file:line` of the target of each `calls` edge out of the `name` of `file`, sorted (the
    /// fork's `calls` / `callsFrom`).
    pub fn calls_of(&self, file: &str, name: &str) -> Vec<String> {
        let id = self.node_in(file, name).id.clone();
        let mut out: Vec<String> = self
            .out_of(|n| n.id == id, &[EdgeKind::Calls])
            .into_iter()
            .map(|(_, t)| kind_qn_at(t))
            .collect();
        out.sort();
        out
    }
}
