//! Compatibility for the two resolve suites that include this shared fixture by path.
use ::cli::registry::tool_registry;
use ::index::{index_repo, IndexOptions};
use ::search::search::corpus::SearchWriter;

#[path = "../../../tessera-tools/tests/tools/indexed_repo.rs"]
mod fixture;
pub use fixture::IndexedRepo;
