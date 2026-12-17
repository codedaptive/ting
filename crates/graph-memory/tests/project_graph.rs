use graph_api::contract;
use graph_memory::MemoryGraph;
use graph_api::FileWrites;
use graph_data::StoreBatch;
use std::sync::Arc;

#[test]
fn index_status() {
    contract::index_status(&MemoryGraph::default());
}

#[test]
fn paired_reads() {
    contract::paired_reads(&MemoryGraph::default());
}

#[test]
fn snapshots() {
    contract::snapshots(&MemoryGraph::default());
}

#[test]
fn stale_stack() {
    let mut layer = MemoryGraph::default();
    let base = Arc::new(MemoryGraph::default());
    layer.pin_base(Arc::clone(&base));
    let row = graph_reader::contracts::rows::t_node("new", shared_model::NodeKind::Function);
    contract::stale_stack(&layer, || {
        base.write_batch(&StoreBatch { nodes: &[row], ..Default::default() }).unwrap();
    });
    use graph_data::GraphError;
    use graph_api::IndexLayer;
    assert!(matches!(layer.last_indexed_at(), Err(GraphError::StaleLayer { .. })));
}

#[test]
fn checkpoint_and_duplicates() {
    use graph_api::IndexStatusReads;
    use graph_reader::{contracts::rows::{edge, t_node}, GraphReader};
    use shared_model::{EdgeKind, NodeKind};
    let old = t_node("a", NodeKind::Class);
    let new = t_node("a", NodeKind::Function);
    let call = edge("a", "a", EdgeKind::Calls, None);
    let reader = graph_memory::InMemoryGraph::new(vec![old, new.clone()], vec![call.clone(), call], vec![]);
    assert_eq!(reader.node_by_id("a"), Some(new));
    assert_eq!(reader.edge_count(), 1);
    let graph = MemoryGraph::default();
    graph.write_batch(&StoreBatch::default()).unwrap();
    assert!(graph.wal_size_bytes() > 0);
    graph.checkpoint();
    assert_eq!(graph.wal_size_bytes(), 0);
}
