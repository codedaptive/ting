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
