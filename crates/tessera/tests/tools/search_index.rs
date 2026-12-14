//! Shared fixture for validation, which still includes this path.
use search_api::SearchResult;
use ::search::search::corpus::{SearchReader, SearchWriter};
use ::search::search::rank::{NodeCatalog, search_nodes, SearchOptions};

#[path = "../../../tessera-tools/tests/tools/search_index.rs"]
mod fixture;
pub use fixture::{SearchIndex, sym};
