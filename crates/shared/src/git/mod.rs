pub mod canonical_path;
pub mod canonical_with_missing_tail;
pub mod default_vcs;
pub mod git_common_dir;
pub mod git_root_by_stat;
pub mod is_same_or_below;
pub mod nearest_existing_directory;
pub mod resolve_path;
pub mod working_copy_root;
pub use canonical_path::canonical_path;
pub use canonical_with_missing_tail::canonical_with_missing_tail;
pub use ccvcslib::Vcs;
pub use default_vcs::default_vcs;
pub use git_common_dir::git_common_dir;
pub use git_root_by_stat::git_root_by_stat;
pub use is_same_or_below::is_same_or_below;
pub use nearest_existing_directory::nearest_existing_directory;
pub use resolve_path::resolve_path;
pub use working_copy_root::working_copy_root;
#[cfg(test)]
mod is_same_or_below_tests;
#[cfg(test)]
mod resolve_path_tests;
