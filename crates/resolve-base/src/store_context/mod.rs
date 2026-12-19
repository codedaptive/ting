//! `StoreContext`: the `ResolutionContext` over the index database (`::store`) and the project root on disk,
//! with bounded per-run memos of its answers (`MemoBounds`) and the counts of its own work (`ContextProfile`,
//! `ReadCounts`).

mod context_memo;
mod context_memo_new;
mod context_profile;
mod disk_entry_exists;
mod is_known_path;
mod is_within_dir;
mod lexical_path_within_root;
mod list_subdirectories;
mod memo_bounds;
mod memo_bounds_default;
mod memo_bounds_none;
mod read_counts;
mod sorted_utf8_names;
mod store_context;
mod store_context_add_counts;
mod store_context_cobol_module;
mod store_context_disk_path;
mod store_context_file_reads;
mod store_context_files_by_stem;
mod store_context_forget_supertypes;
mod store_context_keep;
mod store_context_known_file;
mod store_context_known_name;
mod store_context_memo_hit;
mod store_context_memoized;
mod store_context_method;
mod store_context_new;
mod store_context_profile;
mod store_context_read;
mod store_context_remembered_files;
mod store_context_resolution;
mod store_context_take_error;
mod store_context_with_memo_bounds;
pub use context_profile::ContextProfile;
pub(crate) use disk_entry_exists::disk_entry_exists;
pub(crate) use is_known_path::is_known_path;
pub(crate) use list_subdirectories::list_subdirectories;
pub use memo_bounds::MemoBounds;
pub use read_counts::ReadCounts;
pub use store_context::StoreContext;
#[cfg(test)]
mod context_memo_new_tests;
#[cfg(test)]
mod disk_entry_exists_tests;
#[cfg(test)]
mod is_known_path_tests;
#[cfg(test)]
mod is_within_dir_tests;
#[cfg(test)]
mod lexical_path_within_root_tests;
#[cfg(test)]
mod list_subdirectories_tests;
#[cfg(test)]
mod memo_bounds_default_tests;
#[cfg(test)]
mod memo_bounds_none_tests;
#[cfg(test)]
mod sorted_utf8_names_tests;
#[cfg(test)]
mod store_context_add_counts_tests;
#[cfg(test)]
mod store_context_disk_path_tests;
#[cfg(test)]
mod store_context_file_reads_tests;
#[cfg(test)]
mod store_context_keep_tests;
#[cfg(test)]
mod store_context_known_file_tests;
#[cfg(test)]
mod store_context_known_name_tests;
#[cfg(test)]
mod store_context_memo_hit_tests;
#[cfg(test)]
mod store_context_memoized_tests;
#[cfg(test)]
mod store_context_method_tests;
#[cfg(test)]
mod store_context_profile_tests;
#[cfg(test)]
mod store_context_read_tests;
#[cfg(test)]
mod store_context_remembered_files_tests;
#[cfg(test)]
mod store_context_resolution_tests;
#[cfg(test)]
mod store_context_take_error_tests;
#[cfg(test)]
mod store_context_with_memo_bounds_tests;
