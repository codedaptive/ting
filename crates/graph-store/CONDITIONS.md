# Store graph

The [ordered reader contract](../graph-reader/CONDITIONS.md) runs in `tests/reader.rs`.

- The reader satisfies the outgoing edges sort by kind text then target line column case → tests/reader.rs::outgoing_edges_sort_by_kind_text_then_target_line_column
- The reader satisfies the incoming edges sort by kind then source case → tests/reader.rs::incoming_edges_sort_by_kind_then_source
- The reader satisfies the node lists use the fork orders case → tests/reader.rs::node_lists_use_the_fork_orders
- The reader satisfies the file dependencies follow every edge kind but contains case → tests/reader.rs::file_dependencies_follow_every_edge_kind_but_contains
- The reader satisfies the copybooks case → tests/reader.rs::copybooks

- StoreLookupHost satisfies the symbol lookup contract → tests/lookup.rs::lookup_host
- StoreGraph::open preserves a missing index → tests/lookup.rs::a_missing_index_is_no_index_and_stays_missing
- StoreLookupHost::open reads exact definitions → tests/lookup.rs::names_come_from_the_store
- The generated file predicate recognizes headers and file names → tests/lookup.rs::a_file_flagged_generated_or_named_like_one_is_generated
- Stored edge order and filters leave no error → tests/lookup.rs::stored_edges_respect_line_order_and_kind_filters
- A late sidecar adds text results and leaves no search failure → tests/lookup.rs::the_search_falls_back_without_a_sidecar_and_uses_one_once_written
