//! Values shared between graph readers and writers.
mod batch;
mod catalog;
mod error;
pub mod health;
mod keys;
mod query;
mod reports;
mod results;
mod state_read;
pub use state_read::{StateRead, STATE_READ_TRIES};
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

/// The default name of Ting's per-project index folder (spec rule 0), used when `CCTING_DIR` is unset, blank or
/// invalid, before per-project WSL directory selection.
pub const DEFAULT_INDEX_DIR: &str = ".ccting";

mod worktree_index_mismatch;
mod worktree_mismatch_notice;
pub use worktree_index_mismatch::WorktreeIndexMismatch;
pub use worktree_mismatch_notice::worktree_mismatch_notice;
