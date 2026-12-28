mod capped_hits;
mod capped_hits_add;
mod capped_hits_compare;
mod capped_hits_kept;
mod capped_hits_new;
mod capped_hits_peak;
mod default_max_hits;
mod flat_sparse_drops;
mod grep_error;
mod grep_error_fmt;
mod grep_options;
mod grep_options_default;
mod grep_truncated;
mod has_newline_literal;
mod hit_text;
mod is_canonical_indexed_path;
mod line_hits;
mod line_regex;
mod match_column;
mod normalize_grep_prefix;
mod pattern;
mod rank_paths;
pub(crate) mod raw_hit;
mod raw_search_result;
mod search_files_with;
mod search_index_text;
mod search_stage;
mod searchable_paths;
mod searchable_paths_result;
mod text_bytes;
pub use capped_hits::CappedHits;
pub use default_max_hits::DEFAULT_MAX_HITS;
pub(crate) use flat_sparse_drops::flat_sparse_drops;
pub use grep_error::GrepError;
pub use grep_options::GrepOptions;
pub use grep_truncated::GrepTruncated;
pub(crate) use hit_text::hit_text;
pub use is_canonical_indexed_path::is_canonical_indexed_path;
pub use pattern::js_pattern_error;
pub(crate) use line_hits::line_hits;
pub(crate) use line_regex::line_regex;
pub(crate) use match_column::match_column;
pub use normalize_grep_prefix::normalize_grep_prefix;
pub(crate) use rank_paths::rank_paths;
pub use raw_hit::RawHit;
pub use raw_search_result::RawSearchResult;
use search_files_with::search_files_with;
pub use search_index_text::search_index_text;
pub use search_stage::search_stage;
pub(crate) use searchable_paths::searchable_paths;
pub(crate) use text_bytes::text_bytes;
#[cfg(test)]
mod capped_hits_add_tests;
#[cfg(test)]
mod capped_hits_compare_tests;
#[cfg(test)]
mod capped_hits_kept_tests;
#[cfg(test)]
mod capped_hits_new_tests;
#[cfg(test)]
mod capped_hits_peak_tests;
#[cfg(test)]
mod flat_sparse_drops_tests;
#[cfg(test)]
mod grep_error_fmt_tests;
#[cfg(test)]
mod grep_options_default_tests;
#[cfg(test)]
mod has_newline_literal_tests;
#[cfg(test)]
mod hit_text_tests;
#[cfg(test)]
mod is_canonical_indexed_path_tests;
#[cfg(test)]
mod line_hits_tests;
#[cfg(test)]
mod line_regex_tests;
#[cfg(test)]
mod match_column_tests;
#[cfg(test)]
mod normalize_grep_prefix_tests;
#[cfg(test)]
mod rank_paths_tests;
#[cfg(test)]
mod search_files_with_tests;
#[cfg(test)]
mod search_index_text_tests;
#[cfg(test)]
mod search_stage_tests;
#[cfg(test)]
mod searchable_paths_memory_tests;
#[cfg(test)]
mod searchable_paths_tests;
#[cfg(test)]
mod text_bytes_tests;
