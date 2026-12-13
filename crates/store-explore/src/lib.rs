//! Look up name substrings and the dominant file on a single connection.

mod build_name_substring_index;
pub(crate) use build_name_substring_index::build_name_substring_index;
pub use build_name_substring_index::compute_dominant_file;
mod dominant_file;
pub use dominant_file::dominant_file;
use dominant_file::dominant_file_candidates;
mod generated_paths_among;
pub use generated_paths_among::generated_paths_among;
mod indexed_name_substring;
pub(crate) use indexed_name_substring::indexed_name_substring;
mod is_low_value_file;
pub use is_low_value_file::is_low_value_file;
pub(crate) use is_low_value_file::{name_substring_scan_order, NAME_SUBSTRING_KINDS};
mod nodes_by_name_substring;
pub use nodes_by_name_substring::nodes_by_name_substring;
mod search_name_substring;
pub(crate) use search_name_substring::search_name_substring;
