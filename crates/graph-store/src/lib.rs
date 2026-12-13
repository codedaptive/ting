//! The graph read from the index database: `StoreGraph`, a `GraphReader` over a `::store::Store` opened as a
//! reader (`StoreGraph::open`) or an overlay's merged view (`StoreGraph::from_store`). The algorithms in `graph` read it
//! as they read `reader::InMemoryGraph`, with the same results.
//! `StoreLookupHost` is the symbol lookup's host over the same index: names from the store, the node search on the
//! store and its search sidecar.

mod batch_order;
mod cross_file_paths;
mod in_near_order;
mod store_graph;
mod store_graph_close;
mod store_graph_from_store;
mod store_graph_generated_file_predicate;
mod store_graph_open;
mod store_graph_reader;
mod store_graph_record_error;
mod store_graph_settle;
mod store_graph_store;
mod store_graph_take_error;
mod store_lookup_host;
mod store_lookup_host_graph;
mod store_lookup_host_keep_error;
mod store_lookup_host_open;
mod store_lookup_host_symbol_lookup;
mod store_lookup_host_take_search_error;
pub use store_graph::StoreGraph;
pub use store_lookup_host::StoreLookupHost;
