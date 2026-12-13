//! List files and discover embedded repositories through version control.

mod classify_git_dir;
mod collapse_ignored_listing;
mod collect_git_files;
mod discover_embedded_repo_roots;
mod discover_embedded_repo_roots_with;
mod find_ignored_embedded_repos;
mod find_nested_git_repos;
mod find_unindexed_ignored_repos;
mod find_unindexed_ignored_repos_with;
mod git_dir_kind;
mod gitlink_embedded_repo_skipped;
mod include_ignored_pattern_for;
mod is_ignored_by_enclosing_repo;
mod list_git_ignored_directories;
mod list_ignored_dirs;

pub use collapse_ignored_listing::collapse_ignored_listing;
pub use collect_git_files::collect_git_files;
pub use discover_embedded_repo_roots::discover_embedded_repo_roots;
pub use discover_embedded_repo_roots_with::discover_embedded_repo_roots_with;
pub use find_unindexed_ignored_repos::find_unindexed_ignored_repos;
pub use include_ignored_pattern_for::include_ignored_pattern_for;
pub use is_ignored_by_enclosing_repo::is_ignored_by_enclosing_repo;
pub use list_git_ignored_directories::list_git_ignored_directories;
