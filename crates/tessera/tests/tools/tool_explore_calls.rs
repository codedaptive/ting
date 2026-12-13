//! Shared fixture for validation, which still includes this path.
use ::cli::registry::tool_registry;
use super::indexed_repo;

#[path = "../../../tessera-tools/tests/tools/tool_explore_calls.rs"]
mod fixture;
pub use fixture::explore;
