# graph-memory

The individual method conditions are in [graph-api](../graph-api/CONDITIONS.md).

- MemoryGraph::default supplies an independent empty graph for NodeReads → tests/contract.rs::node_reads
- MemoryGraph::default supplies an independent empty graph for EdgeReads → tests/contract.rs::edge_reads
- MemoryGraph::default supplies an independent empty graph for EdgeWrites → tests/contract.rs::edge_writes
- MemoryGraph::default supplies an independent empty graph for FileReads → tests/contract.rs::file_reads
- MemoryGraph::default supplies an independent empty graph for FileWrites → tests/contract.rs::file_writes
- MemoryGraph::default supplies an independent empty graph for CatalogReads → tests/contract.rs::catalog_reads
- MemoryGraph::default supplies an independent empty graph for CountReads → tests/contract.rs::count_reads
- MemoryGraph::default assigns an independent stable layer and tracks revisions → tests/contract.rs::index_layer
- Stored references support cursor, kind, tail and source reads → tests/contract.rs::reference_reads
- Reference writes preserve duplicate rows and honor retry limits → tests/contract.rs::reference_writes
- Token statistics exclude shadowed paths → tests/contract.rs::stats_reads
- MemoryGraph implements Send, Sync and IndexRead and shares committed rows between threads → tests/contract.rs::index_read
- File-scoped paging and synthesis state satisfy SyncReads → tests/contract.rs::sync_reads
- Metadata updates preserve revision → tests/contract.rs::metadata_writes
- Replacing derived edges records only existing input paths → tests/contract.rs::synthesis_writes
- Stored top-level signatures support case-sensitive lookup → tests/contract.rs::top_level_signature_reads
- persist_resolve_batch satisfies the shared row-id commit contract → tests/contract.rs::commit_resolution
- with_resolution_capacity refuses a batch above capacity → tests/contract.rs::commit_resolution
- Duplicate edges only consume capacity once → tests/contract.rs::commit_resolution
- A zero limit permits a batch containing only a previously stored edge → tests/contract.rs::zero_capacity_keeps_prior_edges_and_accepts_duplicates
- At zero capacity the first new edge fails without disturbing prior edges → tests/contract.rs::zero_capacity_keeps_prior_edges_and_accepts_duplicates

The [ordered reader contract](../graph-reader/CONDITIONS.md) runs in `tests/reader.rs`.

- The reader satisfies the outgoing edges sort by kind text then target line column case → tests/reader.rs::outgoing_edges_sort_by_kind_text_then_target_line_column
- The reader satisfies the incoming edges sort by kind then source case → tests/reader.rs::incoming_edges_sort_by_kind_then_source
- The reader satisfies the node lists use the fork orders case → tests/reader.rs::node_lists_use_the_fork_orders
- The reader satisfies the file dependencies follow every edge kind but contains case → tests/reader.rs::file_dependencies_follow_every_edge_kind_but_contains
- The reader satisfies the copybooks case → tests/reader.rs::copybooks

- A write advances the in-memory stamp → tests/contract.rs::layer_stamps
- pin_base tracks the supplied base revision and detects a later content write → tests/project_graph.rs::stale_stack
- Stored rows and metadata satisfy the index status contract → tests/project_graph.rs::index_status
- Parked rows satisfy the shared paired reference contract → tests/project_graph.rs::paired_reads
- Concurrent revisions satisfy the shared retry contract → tests/project_graph.rs::snapshots
- checkpoint clears outstanding revision bytes → tests/project_graph.rs::checkpoint_and_duplicates
- InMemoryGraph::new keeps the last node per id → tests/project_graph.rs::checkpoint_and_duplicates
- Duplicate edges occupy one row → tests/project_graph.rs::checkpoint_and_duplicates
- last_indexed_at rejects an overlay whose base has moved → tests/project_graph.rs::stale_stack
