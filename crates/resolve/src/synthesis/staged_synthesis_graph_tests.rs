// codechi:test zut
//! Fork 4fdda779 db/synthesis-stage.ts:6,20-41 and callback-synthesizer.ts:5545-5563,5692-5719.
use std::collections::BTreeSet;
use super::{StagedSynthesisGraph, SynthesisGraph};
use ::shared::{Edge, EdgeKind, Language, Node, NodeKind, ReferenceKind, UnresolvedReference};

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
pub(super) fn edge(source: &str, target: &str, kind: EdgeKind, line: Option<u32>, column: Option<u32>) -> Edge {
    Edge { source: source.into(), target: target.into(), kind, line, column, metadata: None, provenance: None }
}
pub(super) fn go_edge() -> Edge {
    Edge { source: "owner".into(), target: "method".into(), kind: EdgeKind::Contains, line: Some(7), column: None, provenance: None,
        metadata: Some(serde_json::Map::from_iter([("synthesizedBy".into(), "go-method-contains".into())])) }
}
pub(super) fn go_graph() -> Graph {
    use ::resolve_base::test_support::node;
    Graph { nodes: vec![node("owner", NodeKind::TypeAlias, "B", "B", "pkg/types.go", Language::Go, 3),
        node("method", NodeKind::Method, "m", "B::m", "pkg/method.go", Language::Go, 7)],
        languages: BTreeSet::from([Language::Go]), ..Graph::default() }
}
fn marked(mut e: Edge, value: serde_json::Value) -> Edge {
    e.metadata = Some(serde_json::Map::from_iter([("synthesizedBy".into(), value)])); e
}

#[test]
fn zut_hides_non_null_synthesized_metadata_and_keeps_null() {
    let graph = Graph { edges: vec![marked(edge("a", "x", EdgeKind::Contains, None, None), false.into()),
        marked(edge("b", "x", EdgeKind::Contains, None, None), 0.into()),
        marked(edge("c", "x", EdgeKind::Contains, None, None), "old".into()),
        marked(edge("d", "x", EdgeKind::Contains, None, None), serde_json::Value::Null)], ..Graph::default() };
    let view = StagedSynthesisGraph { inner: &graph, staged: vec![] };
    assert_eq!(view.edges_in("x", &[]), vec![marked(edge("d", "x", EdgeKind::Contains, None, None), serde_json::Value::Null)]);
    assert!(view.edges_out("a", &[]).is_empty());
    assert_eq!(view.edges_out("d", &[]).len(), 1);
}
#[test]
fn zut_orders_inner_and_staged_edges_and_drops_identity_duplicates() {
    let a = edge("s", "a", EdgeKind::Contains, None, None);
    let b = edge("s", "b", EdgeKind::Contains, Some(2), None);
    let c = edge("s", "b", EdgeKind::Contains, Some(2), Some(1));
    let call = edge("s", "z", EdgeKind::Calls, None, None);
    let graph = Graph { edges: vec![c.clone(), a.clone()], ..Graph::default() };
    let mut duplicate = a.clone(); duplicate.metadata = Some(serde_json::Map::new());
    let view = StagedSynthesisGraph { inner: &graph, staged: vec![b.clone(), call.clone(), duplicate, b.clone()] };
    assert_eq!(view.edges_out("s", &[]), vec![call, a, b, c]);
}
#[test]
fn zut_orders_incoming_by_kind_source_line_column() {
    let a = edge("a", "t", EdgeKind::Contains, None, None);
    let b = edge("a", "t", EdgeKind::Contains, Some(1), None);
    let c = edge("a", "t", EdgeKind::Contains, Some(1), Some(1));
    let d = edge("z", "t", EdgeKind::Calls, None, None);
    let graph = Graph { edges: vec![c.clone(), d.clone()], ..Graph::default() };
    let view = StagedSynthesisGraph { inner: &graph, staged: vec![b.clone(), a.clone(), b.clone()] };
    assert_eq!(view.edges_in("t", &[]), vec![d, a, b, c]);
}
#[test]
fn zut_filters_kinds_and_endpoints_in_both_directions() {
    let graph = Graph { edges: vec![edge("s", "t", EdgeKind::Calls, None, None)], ..Graph::default() };
    let view = StagedSynthesisGraph { inner: &graph, staged: vec![edge("s", "t", EdgeKind::Contains, None, None), edge("s", "t", EdgeKind::Calls, None, None), edge("other", "else", EdgeKind::Contains, None, None)] };
    let expected = vec![edge("s", "t", EdgeKind::Contains, None, None)];
    assert_eq!(view.edges_in("t", &[EdgeKind::Contains]), expected);
    assert_eq!(view.edges_out("s", &[EdgeKind::Contains]), expected);
}
#[test]
fn zut_edges_into_matches_incoming_overlay_across_targets() {
    let stored = edge("a", "x", EdgeKind::Calls, None, None);
    let hidden = marked(edge("old", "y", EdgeKind::Calls, None, None), "old".into());
    let graph = Graph { edges: vec![stored.clone(), hidden], ..Graph::default() };
    let view = StagedSynthesisGraph {
        inner: &graph,
        staged: vec![
            stored,
            edge("b", "y", EdgeKind::Calls, None, None),
            edge("c", "x", EdgeKind::Contains, None, None),
            edge("d", "z", EdgeKind::Calls, None, None),
        ],
    };
    for (kinds, expected) in [(vec![], vec!["a", "b", "c"]), (vec![EdgeKind::Calls], vec!["a", "b"])] {
        let ids = ["x", "y"];
        let mut batch = view.edges_into(&ids, &kinds);
        let mut singles: Vec<_> = ids.iter().flat_map(|id| view.edges_in(id, &kinds)).collect();
        batch.sort_by(|a, b| a.source.cmp(&b.source));
        singles.sort_by(|a, b| a.source.cmp(&b.source));
        assert_eq!(batch, singles);
        assert_eq!(batch.iter().map(|e| e.source.as_str()).collect::<Vec<_>>(), expected);
    }
}
#[test]
fn zut_delegates_node_and_language_reads() {
    let graph = go_graph();
    let view = StagedSynthesisGraph { inner: &graph, staged: vec![] };
    assert_eq!(view.nodes_of_kind(NodeKind::Method), vec![graph.nodes[1].clone()]);
    assert_eq!(view.nodes_by_name("B"), vec![graph.nodes[0].clone()]);
    assert_eq!(view.node_by_id("method"), Some(graph.nodes[1].clone()));
    assert_eq!(view.node_by_id("missing"), None);
    assert_eq!(view.file_languages(), BTreeSet::from([Language::Go]));
}
#[test]
fn zut_answers_the_inner_graphs_failed_references() {
    let extends = ReferenceKind::Edge(EdgeKind::Extends);
    let row = |from: &str, name: &str, kind| UnresolvedReference { from_node_id: from.into(), reference_name: name.into(),
        reference_kind: kind, line: 1, column: 0, file_path: None, language: None, candidates: None, row_id: None,
        ..Default::default()
    };
    let graph = Graph { references: vec![row("a", "Base", extends), row("a", "Iface", ReferenceKind::Edge(EdgeKind::Implements)),
        row("b", "Other", extends)], ..Graph::default() };
    let view = StagedSynthesisGraph { inner: &graph, staged: vec![go_edge()] };
    assert_eq!(view.failed_references_from_nodes(&["a"], &[extends]), vec![row("a", "Base", extends)]);
}

mod integration {
    use super::*;
    use crate::synthesis::{synthesize_callback_edges, SynthPass};
    use ::resolve_base::context::{MemoryContext, ResolutionContext};
    fn enabled(_: &BTreeSet<Language>) -> bool { true }
    fn output(_: &dyn SynthesisGraph, _: &dyn ResolutionContext) -> Vec<Edge> {
        vec![edge("other", "target", EdgeKind::Calls, None, None)]
    }
    fn reads(graph: &dyn SynthesisGraph, _: &dyn ResolutionContext) -> Vec<Edge> {
        if graph.edges_out("owner", &[EdgeKind::Contains]) == vec![go_edge()] {
            vec![edge("reader", "saw", EdgeKind::Calls, None, None)]
        } else { vec![] }
    }
    fn same_pair(_: &dyn SynthesisGraph, _: &dyn ResolutionContext) -> Vec<Edge> {
        vec![edge("owner", "method", EdgeKind::Calls, None, None)]
    }
    fn pass(run: fn(&dyn SynthesisGraph, &dyn ResolutionContext) -> Vec<Edge>) -> SynthPass {
        SynthPass { name: "test", gate: enabled, run }
    }
    #[test]
    fn zit_prerequisite_precedes_pass_edges() {
        assert_eq!(synthesize_callback_edges(&go_graph(), &MemoryContext::default(), &[pass(output)]),
            vec![go_edge(), edge("other", "target", EdgeKind::Calls, None, None)]);
    }
    #[test]
    fn zit_pass_reads_staged_prerequisite() {
        // Fork callback-synthesizer.ts:5345-5351,5545-5563.
        assert_eq!(synthesize_callback_edges(&go_graph(), &MemoryContext::default(), &[pass(reads)]),
            vec![go_edge(), edge("reader", "saw", EdgeKind::Calls, None, None)]);
    }
    #[test]
    fn zit_pass_dedup_does_not_include_prerequisite() {
        assert_eq!(synthesize_callback_edges(&go_graph(), &MemoryContext::default(), &[pass(same_pair)]),
            vec![go_edge(), edge("owner", "method", EdgeKind::Calls, None, None)]);
    }
    #[test]
    fn zit_no_go_language_skips_prerequisite() {
        let mut graph = go_graph(); graph.languages.clear();
        assert_eq!(synthesize_callback_edges(&graph, &MemoryContext::default(), &[pass(output)]), vec![edge("other", "target", EdgeKind::Calls, None, None)]);
    }
    #[test]
    fn zit_prerequisite_is_outside_the_mock_filter() {
        // Fork callback-synthesizer.ts:5692-5708 filters passEdges only.
        let mut graph = go_graph();
        graph.nodes[0].file_path = "pkg/__mocks__/types.go".into();
        graph.nodes[1].file_path = "pkg/__mocks__/method.go".into();
        let mut ctx = MemoryContext::default();
        ctx.add_file("pkg/__mocks__/types.go", "");
        ctx.add_file("pkg/__mocks__/method.go", "");
        for node in &graph.nodes { ctx.add_node(node.clone()); }
        ctx.add_node(::resolve_base::test_support::node("production", NodeKind::Function, "f", "f", "pkg/main.go", Language::Go, 1));
        let pass = pass(|_, _| vec![edge("production", "method", EdgeKind::Calls, None, None), edge("production", "other", EdgeKind::Calls, None, None)]);
        assert_eq!(synthesize_callback_edges(&graph, &ctx, &[pass]),
            vec![go_edge(), edge("production", "other", EdgeKind::Calls, None, None)]);
    }
    #[test]
    fn zit_previous_synthesized_containment_is_hidden_on_rerun() {
        let mut graph = go_graph(); graph.edges.push(go_edge());
        assert_eq!(synthesize_callback_edges(&graph, &MemoryContext::default(), &[]), vec![go_edge()]);
    }
}
