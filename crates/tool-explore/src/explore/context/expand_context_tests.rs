// codechi:test rit
use super::*;
use ::shared::Edge;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::graph::graph::reader::InMemoryGraph;
use ::tool_support::project::test_project::node;

pub(super) fn n(id: &str, kind: NodeKind) -> Node {
    node(id, kind, &format!("src/{id}.rs"), Language::Rust)
}
pub(super) fn edge(a: &str, b: &str, kind: EdgeKind) -> Edge {
    Edge {
        source: a.into(),
        target: b.into(),
        kind,
        line: None,
        column: None,
        provenance: None,
        metadata: None,
    }
}
#[test]
fn wide_interface_expansion_obeys_quarter_budget_even_without_bfs() {
    let root = n("IDisposable", NodeKind::Interface);
    let mut nodes = vec![root.clone()];
    let mut edges = Vec::new();
    for i in 0..15 {
        let id = format!("Impl{i}");
        nodes.push(n(&id, NodeKind::Class));
        edges.push(edge(&id, &root.id, EdgeKind::Implements));
    }
    let g = InMemoryGraph::new(nodes, edges, vec![]);
    let sub = expand_context(
        &g,
        &[root],
        &[],
        &FindRelevantContextOptions {
            max_nodes: 12,
            traversal_depth: 0,
            ..Default::default()
        },
    );
    assert!(sub.nodes().iter().any(|n| n.kind == NodeKind::Class));
    assert!(
        sub.nodes()
            .iter()
            .filter(|n| n.kind == NodeKind::Class)
            .count()
            <= 3
    );
    assert!(sub.len() <= 12);
}
#[test]
fn caps_recover_connectivity_without_edges_to_evicted_nodes() {
    let root = n("run", NodeKind::Function);
    let mut nodes = vec![root.clone()];
    let mut edges = Vec::new();
    for i in 0..30 {
        let mut child = n(&format!("child{i}"), NodeKind::Function);
        child.file_path = if i < 20 {
            "src/spine.rs".into()
        } else {
            format!("tests/t{i}.rs")
        };
        edges.push(edge("run", &child.id, EdgeKind::Calls));
        nodes.push(child);
    }
    let g = InMemoryGraph::new(nodes, edges, vec![]);
    let sub = expand_context(
        &g,
        &[root],
        &[],
        &FindRelevantContextOptions {
            max_nodes: 20,
            traversal_depth: 1,
            ..Default::default()
        },
    );
    assert!(sub.len() <= 20);
    assert!(
        sub.nodes()
            .iter()
            .filter(|n| n.file_path == "src/spine.rs")
            .count()
            <= 5
    );
    assert!(
        sub.nodes()
            .iter()
            .filter(|n| n.file_path.starts_with("tests/"))
            .count()
            <= 3
    );
    assert!(sub
        .edges
        .iter()
        .all(|e| sub.contains(&e.source) && sub.contains(&e.target)));
    assert_eq!(sub.roots, ["run"]);
}
#[test]
fn leaf_entries_do_not_walk_and_zero_budget_stays_empty() {
    let a = n("a", NodeKind::Function);
    let b = n("b", NodeKind::Function);
    let g = InMemoryGraph::new(
        vec![a.clone(), b],
        vec![edge("a", "b", EdgeKind::Calls)],
        vec![],
    );
    assert_eq!(
        expand_context(&g, &[a.clone()], &["a".into()], &Default::default()).len(),
        1
    );
    assert!(expand_context(
        &g,
        &[a],
        &[],
        &FindRelevantContextOptions {
            max_nodes: 0,
            ..Default::default()
        }
    )
    .is_empty());
}
