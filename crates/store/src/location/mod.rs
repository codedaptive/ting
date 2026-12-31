pub mod admit_error;
pub mod admit_existing;
pub mod classify_db_file;
mod configured_index_dir_name;
pub mod create_directory;
pub mod create_directory_in;
mod data_dir_names;
mod database_filename;
pub mod database_path;
pub mod database_path_in;
pub mod db_file_kind;
mod default_index_dir;
mod ensure_gitignore;
pub mod find_indexed_subproject_roots;
pub mod find_indexed_subproject_roots_in;
mod gitignore_content;
pub mod has_foreign_db_file;
pub mod has_foreign_db_file_in;
mod has_index_schema;
pub mod has_key_refused_db_file;
pub mod has_key_refused_db_file_in;
pub mod has_schemaless_db;
pub mod has_schemaless_db_in;
pub mod index_dir;
pub mod index_dir_in;
pub mod index_dir_name;
mod index_dir_name_for;
pub mod is_initialized;
pub mod is_initialized_in;
mod is_sqlite_sized;
pub mod looks_like_project_root;
mod probe_schema;
mod recorded_format;
pub mod remove_database_files;
pub mod remove_directory_in;
mod schema_memo;
mod schema_probe_result;
mod status_is_initialized_in;
mod status_needs_rebuild;
mod status_probe_schema;
pub mod sidecar_path;
pub mod subproject_scan_options;
mod subproject_scan_options_default;
pub use admit_error::AdmitError;
pub use admit_existing::admit_existing;
pub use classify_db_file::classify_db_file;
pub use create_directory::create_directory;
pub use create_directory_in::create_directory_in;
pub(crate) use data_dir_names::WSL_INDEX_DIR;
pub use database_filename::DATABASE_FILENAME;
pub use database_path::database_path;
pub use database_path_in::database_path_in;
pub use db_file_kind::DbFileKind;
pub use default_index_dir::DEFAULT_INDEX_DIR;
pub use find_indexed_subproject_roots::find_indexed_subproject_roots;
pub use find_indexed_subproject_roots_in::find_indexed_subproject_roots_in;
pub use gitignore_content::GITIGNORE_CONTENT;
pub use has_foreign_db_file::has_foreign_db_file;
pub use has_foreign_db_file_in::has_foreign_db_file_in;
pub use has_key_refused_db_file::has_key_refused_db_file;
pub use has_key_refused_db_file_in::has_key_refused_db_file_in;
pub use has_schemaless_db::has_schemaless_db;
pub use has_schemaless_db_in::has_schemaless_db_in;
pub use index_dir::index_dir;
pub use index_dir_in::index_dir_in;
pub use index_dir_name::index_dir_name;
pub use is_initialized::is_initialized;
pub use is_initialized_in::is_initialized_in;
pub use looks_like_project_root::looks_like_project_root;
pub use remove_database_files::remove_database_files;
pub use remove_directory_in::remove_directory_in;
pub use sidecar_path::sidecar_path;
pub use status_is_initialized_in::status_is_initialized_in;
pub use subproject_scan_options::SubprojectScanOptions;
#[cfg(test)]
mod admit_existing_tests;
#[cfg(test)]
mod classify_db_file_tests;
#[cfg(test)]
mod configured_index_dir_name_tests;
#[cfg(test)]
mod create_directory_in_tests;
#[cfg(test)]
mod create_directory_tests;
#[cfg(test)]
mod database_path_in_tests;
#[cfg(test)]
mod database_path_tests;
#[cfg(test)]
mod default_index_dir_tests;
#[cfg(test)]
mod ensure_gitignore_tests;
#[cfg(test)]
mod find_indexed_subproject_roots_tests;
#[cfg(test)]
mod has_foreign_db_file_in_tests;
#[cfg(test)]
mod has_foreign_db_file_tests;
#[cfg(test)]
mod has_index_schema_tests;
#[cfg(test)]
mod has_key_refused_db_file_tests;
#[cfg(test)]
mod has_key_refused_db_file_in_tests;
#[cfg(test)]
mod has_schemaless_db_in_tests;
#[cfg(test)]
mod has_schemaless_db_tests;
#[cfg(test)]
mod index_dir_in_tests;
#[cfg(test)]
mod index_dir_name_for_tests;
#[cfg(test)]
mod index_dir_name_tests;
#[cfg(test)]
mod index_dir_tests;
#[cfg(test)]
mod is_initialized_in_tests;
#[cfg(test)]
mod is_initialized_tests;
#[cfg(test)]
mod is_sqlite_sized_tests;
#[cfg(test)]
mod looks_like_project_root_tests;
#[cfg(test)]
mod probe_schema_tests;
#[cfg(test)]
mod remove_database_files_tests;
#[cfg(test)]
mod remove_directory_in_tests;
#[cfg(test)]
mod schema_memo_tests;
#[cfg(test)]
mod schema_probe_result_tests;
#[cfg(test)]
mod sidecar_path_tests;
#[cfg(test)]
mod subproject_scan_options_default_tests;
mod graph_file_path;
mod identity_name;
mod own_generation_file_path;
pub use graph_file_path::graph_file_path;
pub(crate) use identity_name::IdentityName;
pub use own_generation_file_path::own_generation_file_path;

mod search_file_owner;
#[cfg(test)]
mod search_file_owner_tests;
mod search_generation_path;
#[cfg(test)]
mod search_generation_path_tests;
pub(crate) use search_file_owner::search_file_owner;
pub use search_generation_path::search_generation_path;

#[cfg(test)]
mod identity_name_tests;

mod registry_file_path;
#[cfg(test)]
mod registry_file_path_tests;
pub use registry_file_path::registry_file_path;

mod preparing_graph_file_path;
#[cfg(test)]
mod preparing_graph_file_path_tests;
pub use preparing_graph_file_path::preparing_graph_file_path;

mod own_generation_numbers;
mod search_index_file_path;
#[cfg(test)]
mod search_index_file_path_tests;
pub use own_generation_numbers::own_generation_numbers;
pub use search_index_file_path::search_index_file_path;

mod search_base_path;
#[cfg(test)]
mod search_base_path_tests;
mod search_delta_path;
#[cfg(test)]
mod search_delta_path_tests;
mod remove_store_file_remnants;
#[cfg(test)]
mod remove_store_file_remnants_tests;
mod search_index_files;
mod sibling_files;
mod search_tier_path;
#[cfg(test)]
mod search_tier_path_tests;
mod search_tier_store_file;
#[cfg(test)]
mod search_tier_store_file_tests;
mod search_tier_suffix;
#[cfg(test)]
mod search_tier_suffix_tests;
pub(crate) use remove_store_file_remnants::remove_store_file_remnants;
pub use search_base_path::search_base_path;
pub use search_delta_path::search_delta_path;
pub use search_index_files::search_index_files;
pub(crate) use search_tier_path::search_tier_path;
pub(crate) use search_tier_store_file::search_tier_store_file;
pub use search_tier_suffix::search_tier_suffix;

mod writer_lock_file;
mod rebuild_lock_file;
mod rebuild_folder;
mod install_key_file;
mod errors_log_file;
mod gitignore_filename;
mod sqlite_side_suffixes;
mod search_building_suffix;
mod search_shard_suffix;
mod search_tables_shard_suffix;
mod cold_shard_suffix;
mod lock_takeover_suffix;
mod lock_temp_suffix;
#[cfg(test)]
mod lock_temp_suffix_tests;
mod seed_staging_name;
#[cfg(test)]
mod seed_staging_name_tests;
mod seed_staged_search_path;
#[cfg(test)]
mod seed_staged_search_path_tests;
mod store_file_for;
mod ting_db_name;
mod without_side_suffix;
mod rebuild_entry_of;
#[cfg(test)]
mod rebuild_entry_of_tests;
mod ting_entry;
mod ting_entry_of;
#[cfg(test)]
mod ting_entry_of_tests;
mod kept_entry;
mod kept_reason;
mod removal_report;
mod remove_ting_entries_in;
mod entry_removal;
mod disk_entry_removal;
mod removal_failure;
mod foreign_stores;
mod foreign_stores_own;
mod is_foreign_db_file;
mod judge_store_file;
mod judge_store_file_content;
mod store_file_verdict;
mod store_file_verdict_is_ting;
mod plan_index_entries;
mod plan_rebuild_entries;
mod planned_entry;
mod remove_empty_index_dir_in;
mod remove_entry;
mod remove_planned;
mod whole_listing;
pub use writer_lock_file::WRITER_LOCK_FILE;
pub use rebuild_lock_file::REBUILD_LOCK_FILE;
pub use rebuild_folder::REBUILD_FOLDER;
pub use install_key_file::INSTALL_KEY_FILE;
pub use errors_log_file::ERRORS_LOG_FILE;
pub use gitignore_filename::GITIGNORE_FILENAME;
pub use sqlite_side_suffixes::SQLITE_SIDE_SUFFIXES;
pub use search_building_suffix::SEARCH_BUILDING_SUFFIX;
pub use search_shard_suffix::SEARCH_SHARD_SUFFIX;
pub use search_tables_shard_suffix::SEARCH_TABLES_SHARD_SUFFIX;
pub use cold_shard_suffix::COLD_SHARD_SUFFIX;
pub use lock_takeover_suffix::LOCK_TAKEOVER_SUFFIX;
pub use lock_temp_suffix::lock_temp_suffix;
pub use seed_staging_name::seed_staging_name;
pub use seed_staged_search_path::seed_staged_search_path;
pub use rebuild_entry_of::rebuild_entry_of;
pub use ting_entry::TingEntry;
pub use ting_entry_of::ting_entry_of;
pub use kept_entry::KeptEntry;
pub use kept_reason::KeptReason;
pub use removal_report::RemovalReport;
pub use judge_store_file::judge_store_file;
pub use judge_store_file_content::judge_store_file_content;
pub use store_file_verdict::StoreFileVerdict;
pub use remove_empty_index_dir_in::remove_empty_index_dir_in;
pub use remove_ting_entries_in::remove_ting_entries_in;
pub use entry_removal::EntryRemoval;
pub use disk_entry_removal::DiskEntryRemoval;
pub use removal_failure::RemovalFailure;
