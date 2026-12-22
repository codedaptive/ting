//! What a search sidecar reads: the node catalog in row order, the revision counter and the content revision
//! counter, with the counter helpers the write transaction bumps them by.

pub(super) mod bump_counter;
pub(super) mod bump_content_revision;
pub(super) mod bump_revision;
pub(super) mod catalog_node;
pub(super) mod catalog_rows;
pub(super) mod content_revision;
pub(super) mod content_revision_key;
pub(super) mod counter_clock;
pub(super) mod new_content_epoch;
pub(super) mod new_content_epoch_suffix;
pub(super) mod node_catalog_after;
pub(super) mod node_catalog_of_file;
pub(super) mod read_counter;
pub(super) mod read_revision;
pub(super) mod revision;
pub(super) mod revision_key;
pub use catalog_node::CatalogNode;
#[cfg(test)]
mod bump_counter_tests;
#[cfg(test)]
mod bump_content_revision_tests;
#[cfg(test)]
mod bump_revision_tests;
#[cfg(test)]
mod content_revision_tests;
#[cfg(test)]
mod counter_clock_tests;
#[cfg(test)]
mod new_content_epoch_suffix_tests;
#[cfg(test)]
mod node_catalog_after_tests;
#[cfg(test)]
mod node_catalog_of_file_tests;
#[cfg(test)]
mod read_counter_tests;
#[cfg(test)]
mod read_revision_tests;
#[cfg(test)]
mod revision_tests;
