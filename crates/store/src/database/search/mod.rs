//! What a search sidecar reads: the node catalog in row order, the revision counter and the content revision
//! counter, with the counter helpers the write transaction bumps them by.

pub(super) mod bump_counter;
pub(super) mod bump_revision;
pub(super) mod catalog_node;
pub(super) mod catalog_rows;
pub(super) mod content_revision;
pub(super) mod content_revision_key;
pub(super) mod node_catalog_after;
pub(super) mod node_catalog_of_file;
pub(super) mod read_counter;
pub(super) mod read_revision;
pub(super) mod revision;
pub(super) mod revision_key;
pub use catalog_node::CatalogNode;
