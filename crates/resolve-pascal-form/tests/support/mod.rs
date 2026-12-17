//! Fork 4fdda779 db/synthesis-stage.ts:6,20-41 and callback-synthesizer.ts:5545-5563,5692-5719.
use std::collections::BTreeSet;
use resolve_synthesis_graph::SynthesisGraph;
use ::shared_model::{Edge, EdgeKind, Language, Node, NodeKind, ReferenceKind, UnresolvedReference};

#[derive(Default)]
pub(super) struct Graph {
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
    pub languages: BTreeSet<Language>,
    pub references: Vec<UnresolvedReference>,
}
impl SynthesisGraph for Graph {
    fn nodes_of_kind(&self, kind: NodeKind) -> Vec<Node> { self.nodes.iter().filter(|n| n.kind == kind).cloned().collect() }
    fn node_by_id(&self, id: &str) -> Option<Node> { self.nodes.iter().find(|n| n.id == id).cloned() }
    fn nodes_by_name(&self, name: &str) -> Vec<Node> { self.nodes.iter().filter(|n| n.name == name).cloned().collect() }
    fn file_languages(&self) -> BTreeSet<Language> { self.languages.clone() }
    fn edges_in(&self, id: &str, kinds: &[EdgeKind]) -> Vec<Edge> {
        self.edges.iter().filter(|e| e.target == id && (kinds.is_empty() || kinds.contains(&e.kind))).cloned().collect()
    }
    fn edges_out(&self, id: &str, kinds: &[EdgeKind]) -> Vec<Edge> {
        self.edges.iter().filter(|e| e.source == id && (kinds.is_empty() || kinds.contains(&e.kind))).cloned().collect()
    }
    fn failed_references_from_nodes(&self, ids: &[&str], kinds: &[ReferenceKind]) -> Vec<UnresolvedReference> {
        self.references.iter().filter(|r| ids.contains(&r.from_node_id.as_str()) && kinds.contains(&r.reference_kind)).cloned().collect()
    }
}
