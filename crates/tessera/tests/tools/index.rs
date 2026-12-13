//! Shared fixture for validation, which still includes this path.
use ::graph::graph::store_reader::StoreGraph;
use super::index_path;

#[path = "../../../tessera-tools/tests/tools/index.rs"]
mod fixture;
pub use fixture::written;
