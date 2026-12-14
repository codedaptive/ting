//! Ordered graph reads for traversal and lookup.
mod graph_reader;
pub use graph_reader::GraphReader;

#[cfg(feature = "contracts")]
pub mod contracts;
