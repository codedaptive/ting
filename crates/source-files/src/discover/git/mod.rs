mod classify_git_dir;
mod collapse_ignored_listing;
mod collect_git_files;
mod count_git_unnamed;
mod discover_embedded_repo_roots;
mod discover_embedded_repo_roots_with;
mod find_ignored_embedded_repos;
mod find_nested_git_repos;
mod find_unindexed_ignored_repos;
mod find_unindexed_ignored_repos_with;
mod git_dir_kind;
mod git_file_scan;
mod git_unnamed;
mod git_unnamed_entry;
mod git_visible_files;
mod gitlink_embedded_repo_skipped;
mod include_ignored_pattern_for;
mod is_ignored_by_enclosing_repo;
mod list_git_ignored_directories;
mod list_ignored_dirs;
pub(in crate::discover) use classify_git_dir::classify_git_dir;
pub(in crate::discover) use collapse_ignored_listing::collapse_ignored_listing;
pub(in crate::discover) use collect_git_files::collect_git_files;
pub(in crate::discover) use count_git_unnamed::count_git_unnamed;
pub use discover_embedded_repo_roots::discover_embedded_repo_roots;
pub(in crate::discover) use discover_embedded_repo_roots_with::discover_embedded_repo_roots_with;
pub(in crate::discover) use find_ignored_embedded_repos::find_ignored_embedded_repos;
pub(in crate::discover) use find_nested_git_repos::find_nested_git_repos;
pub use find_unindexed_ignored_repos::find_unindexed_ignored_repos;
pub(in crate::discover) use find_unindexed_ignored_repos_with::find_unindexed_ignored_repos_with;
pub(in crate::discover) use git_dir_kind::GitDirKind;
pub(in crate::discover) use git_file_scan::GitFileScan;
pub(in crate::discover) use git_unnamed::GitUnnamed;
pub(in crate::discover) use git_unnamed_entry::git_unnamed_entry;
pub(in crate::discover) use git_visible_files::git_visible_files;
pub(in crate::discover) use gitlink_embedded_repo_skipped::gitlink_embedded_repo_skipped;
pub use include_ignored_pattern_for::include_ignored_pattern_for;
pub(in crate::discover) use is_ignored_by_enclosing_repo::is_ignored_by_enclosing_repo;
pub(in crate::discover) use list_git_ignored_directories::list_git_ignored_directories;
pub(in crate::discover) use list_ignored_dirs::list_ignored_dirs;
#[cfg(test)]
mod classify_git_dir_tests;
#[cfg(test)]
mod classify_git_dir_integration_tests;
#[cfg(test)]
mod collapse_ignored_listing_tests;
#[cfg(test)]
mod collect_git_files_tests;
#[cfg(all(test, unix))]
mod count_git_unnamed_tests;
#[cfg(all(test, unix))]
mod git_unnamed_entry_tests;
#[cfg(test)]
mod discover_embedded_repo_roots_tests;
#[cfg(test)]
mod discover_embedded_repo_roots_with_tests;
#[cfg(test)]
mod find_ignored_embedded_repos_tests;
#[cfg(test)]
mod find_nested_git_repos_tests;
#[cfg(test)]
mod find_unindexed_ignored_repos_tests;
#[cfg(test)]
mod find_unindexed_ignored_repos_with_tests;
#[cfg(test)]
mod git_dir_kind_tests;
#[cfg(test)]
mod git_visible_files_tests;
#[cfg(test)]
mod gitlink_embedded_repo_skipped_tests;
#[cfg(test)]
mod include_ignored_pattern_for_tests;
#[cfg(test)]
mod is_ignored_by_enclosing_repo_tests;
#[cfg(test)]
mod is_ignored_by_enclosing_repo_integration_tests;
#[cfg(test)]
mod list_git_ignored_directories_tests;
#[cfg(test)]
mod list_git_ignored_directories_integration_tests;
#[cfg(test)]
mod list_ignored_dirs_tests;
#[cfg(test)]
mod list_ignored_dirs_integration_tests;
