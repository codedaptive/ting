//! Where a project's index is on disk, and how it is discarded (the fork's `DATABASE_FILENAME`, `getDatabasePath`
//! and `removeDatabaseFiles` in `src/db/index.ts`, with the data-directory naming of `src/directory.ts` they use),
//! and how indexed sub-projects beneath a workspace root are found (the fork's `findIndexedSubprojectRoots` and
//! `looksLikeProjectRoot` in `src/directory.ts`), how the store already at a path is admitted (`admit_existing`),
//! and what is at a database path (`classify_db_file`).

pub mod admit_existing;
pub mod classify_db_file;
mod configured_index_dir_name;
pub mod create_directory_in;
mod ensure_gitignore;
pub mod find_indexed_subproject_roots_in;
mod has_index_schema;
pub mod has_key_refused_db_file_in;
mod index_dir_name_for;
mod probe_schema;
pub mod remove_database_files;
pub mod remove_directory_in;
pub use admit_error::AdmitError;
pub use admit_existing::admit_existing;
pub use classify_db_file::classify_db_file;
pub use create_directory::create_directory;
pub use create_directory_in::create_directory_in;
pub use database_filename::DATABASE_FILENAME;
pub use database_path::database_path;
pub use database_path_in::database_path_in;
pub use db_file_kind::DbFileKind;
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
pub use remove_directory::remove_directory;
pub use remove_directory_in::remove_directory_in;
pub use subproject_scan_options::SubprojectScanOptions;

pub use store_kit::DEFAULT_INDEX_DIR;
mod paths;
pub use paths::*;
mod probes;
pub use probes::*;
mod folders;
pub use folders::*;
