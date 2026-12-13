//! Rank for reference resolution.

mod ambiguous_name_ceiling;
mod closest_copy;
mod compute_path_proximity;
mod dir_segments;
mod ends_at_scope_boundary;
mod exact_name_confidence;
mod find_best_match;
mod is_decisive_same_file_match;
mod owner_path_of;
mod path_proximity_from_dirs;
mod prefer_call_site_file;
mod shared_dir_depth;
mod ts_class_head;

pub use ambiguous_name_ceiling::AMBIGUOUS_NAME_CEILING;
pub use compute_path_proximity::compute_path_proximity;
pub use ends_at_scope_boundary::ends_at_scope_boundary;
pub use exact_name_confidence::exact_name_confidence;
pub use find_best_match::find_best_match;
pub use owner_path_of::owner_path_of;
pub use prefer_call_site_file::prefer_call_site_file;
pub use shared_dir_depth::shared_dir_depth;
pub use ts_class_head::ts_class_head;
