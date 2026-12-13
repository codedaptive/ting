//! Read nodes, edges, files and the search catalog from one database.

mod files;
pub use files::{all_files, cobol_files_by_stem, distinct_node_names, edges_in, edges_into};
mod edges;
pub use edges::{edges_of_kind, edges_out, edges_out_of, file_by_path, file_hashes};
mod imports;
pub use imports::{id_and_edge, imports_into};
mod metadata_helpers;
pub use metadata_helpers::{json_ref_name, last_indexed_at, max_edge_id};
mod lookups;
pub use lookups::{
    metadata, node_by_id, nodes_by_file, nodes_by_ids, nodes_by_kind, nodes_by_lower_name, nodes_by_name,
};
mod catalog;
pub use catalog::{node_catalog_after, node_catalog_of_file, nodes_by_name_prefix, nodes_by_qualified_name};

mod signatures;
pub use signatures::top_level_signature_nodes;
