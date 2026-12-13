//! Look up references and match resolution edges to their source and target nodes.

mod edge_source_nodes;
use edge_source_nodes::edge_source_nodes;
pub use edge_source_nodes::{failed_references_by_full_name, failed_references_by_tail, failed_references_from_nodes};
mod failed_references_named;
pub use failed_references_named::{
    failed_references_named, failed_references_with_full_name, kept_target_names, pending_references_after,
};
mod pending_references_in_files_after;
pub use pending_references_in_files_after::{pending_references_in_files_after, ranked_resolution_edges};
mod references_from;
pub use references_from::{references_from, references_from_nodes};
mod resolution_edges_by_source_language;
pub use resolution_edges_by_source_language::resolution_edges_by_source_language;
mod resolution_edges_by_target_name;
pub use resolution_edges_by_target_name::resolution_edges_by_target_name;
mod resolution_edges_through;
pub use resolution_edges_through::resolution_edges_through;
mod through_names;
pub use through_names::through_names;
