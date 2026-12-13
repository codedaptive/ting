//! Count graph rows and classify files by how much the index knows about them.

mod counts;
pub use counts::{
    counts, edge_kind_counts, extension_key, failed_parse_count, fallback_only_count,
    fallback_only_counts_by_extension, fallback_only_rows, file_language_counts, is_fallback_only, is_no_extractor,
};
mod is_size_exceeded;
pub use is_size_exceeded::{
    is_size_exceeded, merge_extension_counts, missing_symbols_count, no_extractor_count,
    no_extractor_counts_by_extension, no_extractor_rows, node_kind_counts,
};
mod parsed_file_counts;
pub use parsed_file_counts::{parsed_file_counts, size_exceeded_paths, tally_by_extension, value_counts};
