//! The read side of the graph: the `GraphReader` trait every algorithm reads through, and `InMemoryGraph`, its
//! in-memory implementation, which the tests use.

mod graph_reader;
mod in_memory_graph;
mod in_memory_graph_new;
mod in_memory_graph_reader;
mod rows;
mod sql_order;
pub use graph_reader::GraphReader;
pub use in_memory_graph::InMemoryGraph;
