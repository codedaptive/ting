//! The store-owned explore reads: name substrings and the dominant-file heuristic.

mod build_name_substring_index;
mod compute_dominant_file;
mod default;
mod dominant_file;
mod dominant_file_candidates;
mod dominant_file_result;
mod generated_paths_among;
mod indexed_name_substring;
pub(in crate::database) mod is_low_value_file;
pub(in crate::database) mod name_substring_index;
mod name_substring_kinds;
mod name_substring_match;
mod name_substring_options;
mod name_substring_scan_order;
mod nodes_by_name_substring;
mod search_name_substring;
pub use dominant_file_result::DominantFileResult;
pub use name_substring_match::NameSubstringMatch;
pub use name_substring_options::NameSubstringOptions;
#[cfg(test)]
mod add_file;
#[cfg(test)]
mod add_file_tests;
#[cfg(test)]
mod build_name_substring_index_tests;
#[cfg(test)]
mod compute_dominant_file_tests;
#[cfg(test)]
mod default_tests;
#[cfg(test)]
mod dominant_file_candidates_tests;
#[cfg(test)]
mod dominant_file_result_tests;
#[cfg(test)]
mod dominant_file_tests;
#[cfg(test)]
mod generated_paths_among_tests;
#[cfg(test)]
mod indexed_name_substring_tests;
#[cfg(test)]
mod is_low_value_file_tests;
#[cfg(test)]
mod memo_build_hook;
#[cfg(test)]
mod memo_build_hook_tests;
#[cfg(test)]
mod name_substring_acceleration_tests;
#[cfg(test)]
mod name_substring_index_tests;
#[cfg(test)]
mod name_substring_kinds_tests;
#[cfg(test)]
mod name_substring_match_tests;
#[cfg(test)]
mod name_substring_options_tests;
#[cfg(test)]
mod name_substring_scan_order_tests;
#[cfg(test)]
mod nodes_by_name_substring_tests;
#[cfg(test)]
pub(in crate::database) mod record_reads;
#[cfg(test)]
mod record_reads_tests;
#[cfg(test)]
mod search_name_substring_tests;
#[cfg(test)]
mod sqlite_like_noncharacters_tests;
