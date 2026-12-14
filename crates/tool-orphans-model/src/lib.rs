//! The index and file reads used by orphan and reachability queries.

mod failed_ref;
mod incoming_use;
mod language_key;
mod node_detail;
mod orphan_node;
mod orphans_error;
mod orphans_io;
mod orphans_store;
mod search_hits;
mod text_hit;
mod span_lines;

pub use failed_ref::FailedRef;
pub use incoming_use::{IncomingUse, NOT_A_USE};
pub use span_lines::span_lines;
pub use node_detail::NodeDetail;
pub use orphan_node::OrphanNode;
pub use orphans_error::OrphansError;
pub use orphans_io::OrphansIo;
pub use orphans_store::OrphansStore;
pub use search_hits::SearchHits;
pub use text_hit::TextHit;
pub use language_key::language_key;

#[cfg(feature = "contracts")]
pub mod contracts;
