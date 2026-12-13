use graph_memory::MemoryGraph;

pub fn writer(graph: &MemoryGraph) -> resolve_store_driver::ResolutionWriter<'_> {
    resolve_store_driver::ResolutionWriter {
        graph,
        scope: graph,
        commit: Box::new(|edges, ids, failed| graph.persist_resolve_batch(edges, ids, failed)),
    }
}
