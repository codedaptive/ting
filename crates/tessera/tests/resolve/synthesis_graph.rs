// codechi:test rit
//! Object-safe synthesis graph reads (fork 4fdda779, callback-synthesizer.ts's QueryBuilder reads).

use ::resolve::synthesis::{StoreSynthesisGraph, SynthesisGraph};
use ::resolve_base::test_support::TempStore;
use ::shared::NodeKind;

#[test]
fn rit_an_empty_store_can_be_read_through_the_trait_object() {
    let temp = TempStore::new("synthesis-graph");
    let view = StoreSynthesisGraph::new(&temp.store);
    let graph: &dyn SynthesisGraph = &view;
    assert!(graph.nodes_of_kind(NodeKind::Method).is_empty());
    assert!(graph.edges_out("missing", &[]).is_empty());
    assert!(graph.edges_in("missing", &[]).is_empty());
    assert!(graph.node_by_id("missing").is_none());
    assert!(graph.nodes_by_name("missing").is_empty());
    assert!(graph.file_languages().is_empty());
    assert!(view.take_error().is_none());
}
