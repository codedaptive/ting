//! The index and file reads used by orphan and reachability queries.

mod failed_ref;
mod incoming_use;
mod is_guess;
mod language_key;
mod node_detail;
mod orphan_node;
mod orphans_error;
mod orphans_io;
mod orphans_store;
mod search_hits;
mod text_hit;

pub use failed_ref::FailedRef;
pub use incoming_use::IncomingUse;
pub use node_detail::NodeDetail;
pub use orphan_node::OrphanNode;
pub use orphans_error::OrphansError;
pub use orphans_io::OrphansIo;
pub use orphans_store::OrphansStore;
pub use search_hits::SearchHits;
pub use text_hit::TextHit;
pub use is_guess::CERTAIN_NAME_MATCH;
pub use is_guess::LOW_CONFIDENCE;
pub use is_guess::is_guess;
pub use language_key::language_key;

#[cfg(feature = "test-support")]
pub mod test_support;
