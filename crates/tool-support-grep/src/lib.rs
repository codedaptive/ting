//! tool-support's text search: the indexed files in scope, an in-process regex search of their text, the hit cap, and the JS pattern check.

mod default_max_hits;
mod grep_options;
mod grep_options_default;
mod grep_truncated;
mod is_canonical_indexed_path;
mod normalize_grep_prefix;
mod rank_paths;
mod raw_search_result;
mod search_index_text;
mod search_stage;
mod searchable_paths;
mod searchable_paths_result;

pub use default_max_hits::DEFAULT_MAX_HITS;
pub use grep_options::GrepOptions;
pub use grep_truncated::GrepTruncated;
pub use is_canonical_indexed_path::is_canonical_indexed_path;
pub use normalize_grep_prefix::normalize_grep_prefix;
use rank_paths::rank_paths;
pub use raw_search_result::RawSearchResult;
pub use search_index_text::search_index_text;
pub use search_stage::search_stage;
use searchable_paths::searchable_paths;
