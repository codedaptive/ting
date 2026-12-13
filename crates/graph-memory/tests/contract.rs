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
contracts!(index_layer, reference_reads, reference_writes, stats_reads, index_read);
contracts!(sync_reads, metadata_writes, synthesis_writes, top_level_signature_reads);

#[test]
fn commit_resolution() {
    let graph = MemoryGraph::default();
    graph_api::contract::commit_resolution(&graph, &|edges, ids, failed| {
        graph.persist_resolve_batch(edges, ids, failed)
    });
}
