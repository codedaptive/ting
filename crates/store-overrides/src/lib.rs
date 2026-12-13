//! Apply file, edge and reference changes to an overlay without writing its base.

mod content_paths;
use content_paths::copy_base_key_groups;
pub use content_paths::{content_paths, copy_base_references, copy_parked_base_references};
mod delete_merged_edges;
pub use delete_merged_edges::{delete_merged_edges, drop_merged_file, layered_edge_by_id, layered_edge_keys};
mod hide_base_edge;
pub use hide_base_edge::{hide_base_edge, hide_base_reference, overlay_reference_ids, overlay_references};
mod parked_base_references;
pub use parked_base_references::{layered_reference_by_id, shadow_with_paths};
use parked_base_references::{parked_base_references, tombstone_path};
mod write_merged_rows;
pub use write_merged_rows::write_merged_rows;
