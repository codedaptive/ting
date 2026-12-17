use graph_memory::MemoryGraph;

macro_rules! contracts {
    ($($name:ident),*) => {$(
        #[test]
        fn $name() {
            graph_api::contract::$name(MemoryGraph::default);
        }
    )*};
}
contracts!(node_reads, edge_reads, file_reads, count_reads, catalog_reads, file_writes, edge_writes);
contracts!(layer_stamps, index_layer, reference_reads, reference_writes, stats_reads, index_read);
contracts!(sync_reads, metadata_writes, synthesis_writes, top_level_signature_reads);

#[test]
fn commit_resolution() {
    let graph = MemoryGraph::with_resolution_capacity(1);
    graph_api::contract::commit_resolution(&graph, &|edges, ids, failed| {
        graph.persist_resolve_batch(edges, ids, failed)
    });
}

#[test]
fn zero_capacity_keeps_prior_edges_and_accepts_duplicates() {
    use graph_api::{EdgeReads, FileWrites};
    use graph_data::{GraphError, StoreBatch};
    use shared_model::{Edge, EdgeKind};
    let graph = MemoryGraph::with_resolution_capacity(0);
    let edge = Edge {
        source: "a".into(), target: "b".into(), kind: EdgeKind::Calls,
        line: Some(1), column: None, metadata: None, provenance: None,
    };
    graph.write_batch(&StoreBatch { edges: &[edge.clone()], ..Default::default() }).unwrap();
    let duplicate = graph.persist_resolve_batch(&[edge.clone()], &[], &[]).unwrap();
    assert_eq!((duplicate.written.edges, duplicate.written.duplicate_edges), (0, 1));
    let next = Edge { line: Some(2), ..edge.clone() };
    assert!(matches!(graph.persist_resolve_batch(&[next], &[], &[]), Err(GraphError::Backend(_))));
    assert_eq!(graph.edges_out("a", &[]).unwrap(), [edge]);
}
