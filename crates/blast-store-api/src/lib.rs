//! The graph queries used by the blast walk.
mod blast_node;
mod blast_store;
mod incoming_edge;

pub use blast_node::BlastNode;
pub use blast_store::BlastStore;
pub use incoming_edge::IncomingEdge;

/// Checks shared by blast graph implementations.
#[cfg(feature = "contracts")]
pub mod contracts;
