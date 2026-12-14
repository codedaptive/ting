//! Store-backed fixtures for the interface synthesis tests (4fdda779, callback-synthesizer.ts:1740-1881), copied
//! from crates/resolve/src/synthesis/interface/interface_fixture_tests.rs with the tests that use them.

use ::resolve_interface::interface_override_edges;
use ::resolve_synthesis_graph::StoreSynthesisGraph;
use ::resolve_context_memory::MemoryContext;
use ::resolve_base_model::test_support::node;
use ::shared_model::{Edge, EdgeKind, Language, Node, NodeKind};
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
    let temp = crate::support::temp_store("interface-pass");
    temp.store
        .write_batch(&StoreBatch {
            nodes,
            edges,
            ..StoreBatch::default()
        })
        .unwrap();
    let graph = StoreSynthesisGraph::new(&temp.store);
    let result = interface_override_edges(&graph, &MemoryContext::default());
    assert!(graph.errors.take().is_none());
    result
}
