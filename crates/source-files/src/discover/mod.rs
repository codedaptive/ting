//! File discovery for a repo root, the discovery half of the fork's `src/extraction/index.ts`: `git ls-files` plus
//! untracked-not-ignored files, the built-in ignore set, `.gitignore` at every level (git applies nested ones to
//! untracked files only), git's `info/exclude` and `core.excludesFile`, the project's include and exclude patterns,
//! embedded repos, gitlinks and worktrees, build
//! output below `src/`, and a directory walk when git does not list the root. Patterns match as the fork's npm
//! `ignore` matcher does on these points: case-insensitively, braces literal, and a path under an ignored folder
//! stays ignored.
//!
//! `env_index_folder` (crate-internal, as `crate::env_index_folder`) names the index folder this process's
//! `CCTING_DIR` sets (`.ccting` by default), by `index_folder_from`'s rule; the walk and the git listing skip it
//! beside `.ccting`, every `.ccting-*`, `.codegraph` and every `.codegraph-*`. `ignore/` composes discovery rules using
//! `::shared::GitignoreRules`, the generic pattern matcher; `git/` holds the git-backed listing, `walk/` the
//! directory walk and path helpers. Discovery's crate-internal items are brought in here so each file names them by
//! one path, `crate::discover::<item>`.
//! `is_index_folder` is public, as `crate::is_index_folder`: the rule sync's watcher applies. `would_index` (and
//! `would_index_all` for many paths) answers, per path, whether `scan_directory_with_options` lists it (or lists the
//! same file under another case's spelling) and, for a no, why (`IndexAnswer`).

mod env_index_folder;
mod git;
mod ignore;
mod index_answer;
mod index_answer_display;
mod index_folder_from;
mod listed_under_other_case;
mod scan_config;
mod scan_config_default;
mod scan_directory;
mod scan_directory_with_options;
mod scan_skip_stats;
mod tally_skip;
mod walk;
mod would_index;
mod would_index_all;
pub use git::discover_embedded_repo_roots;
pub use git::find_unindexed_ignored_repos;
pub use git::include_ignored_pattern_for;
pub use ignore::build_default_ignore;
pub use ignore::build_scope_ignore;
pub use ignore::DefaultIgnore;
pub use ignore::ScopeIgnore;
pub use index_answer::IndexAnswer;
pub use scan_config::ScanConfig;
pub use scan_directory::scan_directory;
pub use scan_directory_with_options::scan_directory_with_options;
pub use scan_skip_stats::ScanSkipStats;
pub use walk::is_index_folder;
pub(crate) use env_index_folder::env_index_folder;
pub use would_index::would_index;
pub use would_index_all::would_index_all;
use tally_skip::tally_skip;
use git::classify_git_dir;
use index_folder_from::index_folder_from;
use git::collapse_ignored_listing;
use git::collect_git_files;
use git::discover_embedded_repo_roots_with;
use git::find_ignored_embedded_repos;
use git::find_nested_git_repos;
use git::find_unindexed_ignored_repos_with;
use git::git_visible_files;
use git::gitlink_embedded_repo_skipped;
use git::is_ignored_by_enclosing_repo;
use git::list_git_ignored_directories;
use git::list_ignored_dirs;
use git::GitDirKind;
use ignore::build_default_ignore_with;
use ignore::build_output_folder_under_src;
use ignore::build_scope_ignore_with;
use ignore::default_ignore_patterns;
use ignore::defaults_only_ignore;
use ignore::optional_rules;
use ignore::read_git_exclude_extra_patterns;
use ignore::read_gitignore_patterns;
use ignore::read_rule_file_patterns;
use ignore::JVM_BUILD_PACKAGE_DIRS;
use listed_under_other_case::listed_under_other_case;
pub use walk::collect_included_files;
use walk::count_unheld_ignored;
use walk::has_git_or_index_part;
use walk::include_static_roots;
use walk::normalize_path;
use walk::relative_path;
use walk::root_relative_path;
use walk::scan_directory_walk;
use walk::UniquePaths;
#[cfg(test)]
mod index_answer_display_tests;
#[cfg(test)]
mod index_folder_from_tests;
#[cfg(test)]
mod scan_config_tests;
#[cfg(test)]
mod scan_directory_tests;
#[cfg(test)]
mod scan_directory_with_options_tests;
#[cfg(test)]
mod tally_skip_tests;
