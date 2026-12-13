# graph-memory

The individual method conditions are in [graph-api](../graph-api/CONDITIONS.md).

- MemoryGraph::default supplies an independent empty graph for NodeReads → tests/contract.rs::node_reads
- MemoryGraph::default supplies an independent empty graph for EdgeReads → tests/contract.rs::edge_reads
- MemoryGraph::default supplies an independent empty graph for EdgeWrites → tests/contract.rs::edge_writes
- MemoryGraph::default supplies an independent empty graph for FileReads → tests/contract.rs::file_reads
- MemoryGraph::default supplies an independent empty graph for FileWrites → tests/contract.rs::file_writes
- MemoryGraph::default supplies an independent empty graph for CatalogReads → tests/contract.rs::catalog_reads
- MemoryGraph::default supplies an independent empty graph for CountReads → tests/contract.rs::count_reads
