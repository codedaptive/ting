//! Values shared between graph readers and writers.
mod batch;
mod catalog;
mod error;
pub mod health;
mod keys;
mod query;
mod reports;
mod results;
pub use batch::*;
pub use catalog::CatalogNode;
pub use error::GraphError;
pub use keys::{ReferenceKey, StoreBatch};
pub use query::{EdgeKey, NameSubstringMatch, NameSubstringOptions};
pub use reports::*;
pub use results::*;

mod layer_id;
pub use layer_id::LayerId;
mod search;
pub use search::{dominant_file, node_search_tokens, useful_file};

/// The reference kinds resolution settles before the others (the fork's `getUnresolvedReferencesBatchAfter`, #1577).
pub const PREREQUISITE_KINDS: [&str; 3] = ["imports", "extends", "implements"];

mod retry;
pub use retry::{receiver_name, retryable_ids};

/// Metadata keys used by layer stamps.
pub mod status;
