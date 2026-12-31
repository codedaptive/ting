mod collect_included_files_with;
mod count_unheld_ignored;
mod count_unheld_ignored_unreadable;
mod count_unnamed;
#[cfg(test)]
mod count_unnamed_tests;
mod unnamed_match;
mod unnamed_twin;
mod unnamed_twins;
#[cfg(test)]
mod unnamed_twin_tests;
mod has_git_or_index_part;
mod include_reaches_below;
mod include_walk;
mod include_walk_claim_folder;
mod include_walk_excluded;
mod include_walk_included_source;
mod include_walk_visit;
mod include_walk_walk;
mod include_walk_count_unreadable;
mod pruned_scope_ignores_folder;
pub(in crate::discover) use scope_ignores::ScopeIgnores;
mod include_static_roots;
mod pruned_scope;
mod scope_ignores;
mod is_index_folder;
mod is_plain_folder_name;
mod is_unnamed_source_with;
mod normalize_path;
mod read_unnamed_twins;
mod relative_path;
mod root_relative_path;
mod scan_directory_walk;
mod scoped;
mod unique_paths;
mod unique_paths_insert;
pub(in crate::discover) use collect_included_files_with::collect_included_files_with;
pub(in crate::discover) use count_unheld_ignored::count_unheld_ignored;
pub(in crate::discover) use count_unnamed::count_unnamed;
pub(in crate::discover) use unnamed_twin::unnamed_twin;
pub(in crate::discover) use has_git_or_index_part::has_git_or_index_part;
pub(in crate::discover) use include_static_roots::include_static_roots;
pub use is_index_folder::is_index_folder;
pub(in crate::discover) use is_plain_folder_name::is_plain_folder_name;
pub(in crate::discover) use normalize_path::normalize_path;
pub(in crate::discover) use relative_path::relative_path;
pub(in crate::discover) use root_relative_path::root_relative_path;
pub(in crate::discover) use scan_directory_walk::scan_directory_walk;
pub(in crate::discover) use unique_paths::UniquePaths;
#[cfg(test)]
mod count_unheld_ignored_tests;
#[cfg(test)]
mod count_unheld_ignored_entry_kinds_tests;
#[cfg(test)]
mod count_unheld_ignored_unreadable_tests;
#[cfg(test)]
mod failing_file_source;
#[cfg(all(test, unix))]
mod unnamed_fixture;
#[cfg(all(test, unix))]
mod collect_included_files_with_tests;
#[cfg(all(test, unix))]
mod count_unheld_ignored_unnamed_tests;
#[cfg(all(test, unix))]
mod scan_directory_walk_unnamed_tests;
#[cfg(all(test, unix))]
mod lossy_name_tests;
#[cfg(test)]
mod has_git_or_index_part_tests;
#[cfg(test)]
mod include_reaches_below_tests;
#[cfg(test)]
mod include_static_roots_tests;
#[cfg(test)]
mod is_index_folder_tests;
#[cfg(test)]
mod is_plain_folder_name_tests;
#[cfg(all(test, unix))]
mod is_unnamed_source_with_tests;
#[cfg(test)]
mod normalize_path_tests;
#[cfg(all(test, unix))]
mod read_unnamed_twins_tests;
#[cfg(test)]
mod relative_path_tests;
#[cfg(test)]
mod root_relative_path_tests;
#[cfg(test)]
mod scan_directory_walk_tests;
#[cfg(test)]
mod scoped_tests;
#[cfg(test)]
mod unnamed_twins_tests;
#[cfg(test)]
mod unique_paths_tests;
#[cfg(test)]
mod unique_paths_insert_tests;
#[cfg(test)]
mod include_walk_fixture;
#[cfg(test)]
mod include_walk_claim_folder_tests;
#[cfg(test)]
mod include_walk_count_unreadable_tests;
#[cfg(test)]
mod include_walk_excluded_tests;
#[cfg(test)]
mod include_walk_included_source_tests;
#[cfg(test)]
mod include_walk_visit_tests;
#[cfg(test)]
mod include_walk_walk_tests;
#[cfg(test)]
mod pruned_scope_ignores_folder_tests;
