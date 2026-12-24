//! Where a project's index is on disk, and how it is discarded (the fork's `DATABASE_FILENAME`, `getDatabasePath`
//! and `removeDatabaseFiles` in `src/db/index.ts`, with the data-directory naming of `src/directory.ts` they use),
//! and how indexed sub-projects beneath a workspace root are found (the fork's `findIndexedSubprojectRoots` and
//! `looksLikeProjectRoot` in `src/directory.ts`), how the store already at a path is admitted (`admit_existing`),
//! and what is at a database path (`classify_db_file`).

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
pub mod looks_like_project_root;
mod probe_schema;
pub mod remove_database_files;
pub mod remove_directory_in;
mod schema_memo;
mod schema_probe_result;
mod sidecar_path;
pub mod subproject_scan_options;
mod subproject_scan_options_default;
mod cold_shard_suffix;
mod errors_log_file;
mod gitignore_filename;
mod immutable_read;
mod immutable_read_verdict;
mod immutable_uri;
mod install_key_file;
mod disk_entry_removal;
mod entry_removal;
mod is_foreign_db_file;
mod is_foreign_store_file;
mod is_foreign_store_file_with_key;
mod kept_entry;
mod kept_reason;
mod lock_takeover_suffix;
mod lock_temp_suffix;
mod plan_rebuild_entries;
mod plan_removal;
mod planned_entry;
mod read_install_key_bytes;
mod rebuild_entry_of;
mod rebuild_folder;
mod rebuild_lock_file;
mod removal_failure;
mod removal_failure_at;
mod removal_report;
mod remove_empty_index_dir_in;
mod remove_entry;
mod remove_planned;
mod search_base_path;
mod search_building_suffix;
mod search_delta_path;
mod search_index_filename;
mod search_shard_suffix;
mod search_tables_shard_suffix;
mod search_tier_suffix;
mod seed_staged_search_path;
mod seed_staging_name;
mod sqlite_side_suffixes;
mod ting_db_name;
mod ting_entry;
mod ting_entry_of;
mod whole_listing;
mod without_side_suffix;
mod writer_lock_file;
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
pub use subproject_scan_options::SubprojectScanOptions;
pub use cold_shard_suffix::COLD_SHARD_SUFFIX;
pub use errors_log_file::ERRORS_LOG_FILE;
pub use gitignore_filename::GITIGNORE_FILENAME;
pub use install_key_file::INSTALL_KEY_FILE;
pub use disk_entry_removal::DiskEntryRemoval;
pub use entry_removal::EntryRemoval;
pub use is_foreign_store_file::is_foreign_store_file;
pub use kept_entry::KeptEntry;
pub use kept_reason::KeptReason;
pub use lock_takeover_suffix::LOCK_TAKEOVER_SUFFIX;
pub use lock_temp_suffix::lock_temp_suffix;
use rebuild_entry_of::rebuild_entry_of;
pub use rebuild_folder::REBUILD_FOLDER;
pub use rebuild_lock_file::REBUILD_LOCK_FILE;
pub use removal_failure::RemovalFailure;
pub use removal_report::RemovalReport;
pub use remove_empty_index_dir_in::remove_empty_index_dir_in;
pub use search_base_path::search_base_path;
pub use search_building_suffix::SEARCH_BUILDING_SUFFIX;
pub use search_delta_path::search_delta_path;
pub use search_index_filename::SEARCH_INDEX_FILENAME;
pub use search_shard_suffix::SEARCH_SHARD_SUFFIX;
pub use search_tables_shard_suffix::SEARCH_TABLES_SHARD_SUFFIX;
pub use search_tier_suffix::search_tier_suffix;
pub use seed_staged_search_path::seed_staged_search_path;
pub use seed_staging_name::seed_staging_name;
pub use sqlite_side_suffixes::SQLITE_SIDE_SUFFIXES;
pub use ting_entry::TingEntry;
pub use ting_entry_of::ting_entry_of;
pub use writer_lock_file::WRITER_LOCK_FILE;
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
mod looks_like_project_root_tests;
#[cfg(test)]
mod probe_schema_tests;
#[cfg(test)]
mod remove_database_files_tests;
#[cfg(test)]
mod schema_memo_tests;
#[cfg(test)]
mod schema_probe_result_tests;
#[cfg(test)]
mod sidecar_path_tests;
#[cfg(test)]
mod subproject_scan_options_default_tests;
#[cfg(test)]
mod immutable_uri_tests;
#[cfg(test)]
mod lock_temp_suffix_tests;
#[cfg(test)]
mod rebuild_entry_of_tests;
#[cfg(test)]
mod search_base_path_tests;
#[cfg(test)]
mod search_delta_path_tests;
#[cfg(test)]
mod search_tier_suffix_tests;
#[cfg(test)]
mod seed_staged_search_path_tests;
#[cfg(test)]
mod seed_staging_name_tests;
#[cfg(test)]
mod ting_entry_of_tests;
