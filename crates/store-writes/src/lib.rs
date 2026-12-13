//! Write batches and replace or delete rows by file, name or key.

mod deletion;
pub use deletion::{
    check_removed_metadata, delete_edge_rows, delete_edge_rows_by_key, delete_edges_by_id, delete_edges_by_key,
    delete_file_rows, delete_metadata,
};
mod references;
pub use references::{
    delete_reference_rows, delete_references_by_key, delete_references_by_row_id, delete_rows_of_file, insert_edges,
};
mod node_rows;
pub use node_rows::{insert_nodes, park_references, park_references_by_key};
mod replace;
pub use replace::{
    persist_resolve_batch, reference_key_rows, reference_values, replace_edges_by_key_with_references,
    replace_edges_with_references, replace_file_rows, set_metadata,
};
mod batch;
pub use batch::{upsert_metadata, write_batch, write_batch_with_metadata, write_rows};
