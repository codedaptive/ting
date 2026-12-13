//! Count graph rows and classify files by how much the index knows about them.

mod counts;
mod diagnostics;
mod parsed_file_counts;

pub use counts::{
    counts, edge_kind_counts, failed_parse_count, fallback_only_count, fallback_only_counts_by_extension,
    fallback_only_rows, file_language_counts,
};
pub use diagnostics::{
    merge_extension_counts, missing_symbols_count, no_extractor_count, no_extractor_counts_by_extension,
    no_extractor_rows, node_kind_counts,
};
pub use parsed_file_counts::{parsed_file_counts, size_exceeded_paths, value_counts};
