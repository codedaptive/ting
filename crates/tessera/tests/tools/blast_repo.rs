//! Shared fixture for validation, which still includes this path.
use ::index::{index_repo, IndexOptions};
use ::search::search::corpus::SearchWriter;

#[path = "../../../tessera-tools/tests/tools/git_repo.rs"]
mod fixture;
pub use fixture::BlastRepo;
