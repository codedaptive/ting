//! Store-backed fixtures for the interface synthesis tests (4fdda779, callback-synthesizer.ts:1740-1881), copied
//! from crates/resolve/src/synthesis/interface/interface_fixture_tests.rs with the tests that use them.

use ::resolve::synthesis::interface::interface_override_edges;
use ::resolve::synthesis::StoreSynthesisGraph;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, TempStore};
use ::shared::{Edge, EdgeKind, Language, Node, NodeKind};
use ::store::StoreBatch;

pub(crate) fn n(id: &str, kind: NodeKind, name: &str, line: u32) -> Node {
    node(
        id,
        kind,
        name,
        id,
        &format!("{id}.swift"),
        Language::Swift,
        line,
    )
}

pub(crate) fn e(source: &str, target: &str, kind: EdgeKind) -> Edge {
    Edge {
        source: source.into(),
        target: target.into(),
        kind,
        metadata: None,
        line: None,
        column: None,
        provenance: None,
    }
}

pub(crate) fn run(nodes: &[Node], edges: &[Edge]) -> Vec<Edge> {
    let temp = TempStore::new("interface-pass");
    temp.store
        .write_batch(&StoreBatch {
            nodes,
            edges,
            ..StoreBatch::default()
        })
        .unwrap();
    let graph = StoreSynthesisGraph::new(&temp.store);
    let result = interface_override_edges(&graph, &MemoryContext::default());
    assert!(graph.take_error().is_none());
    result
}
