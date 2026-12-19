//! The project writer lock, as the fork's `writer-lock`: at most one long-lived writer (the process that owns a
//! project's watcher and sync) per project, across state dirs. `writer.pid` (or
//! `rebuild.pid`, taken by a rebuild or CLI sync) in the selected index folder holds the writer's record.
//! Records carry the root and, when readable, an index identity and process start time for detecting copied
//! indexes and reused PIDs. CLI selected-target calls use that database's identity; root-based public APIs
//! other than `is_rebuild_in_progress_in` and `rebuild_in_progress_in` use the project's database in the process's own folder
//! (`CCTING_DIR`, `process_index_folder`, as the store resolves it), which need not be the selected database.
//! The copied-index rule checks the recorded root and identities against the caller-selected identity,
//! including the recorded root's current index directory and database (in the caller's index folder,
//! the default folder when None). Matching identities exempt a record because a holder can follow replacements
//! behind aliases even when its stamp is out of date.
//! So a copy at another path (cp -R, rsync, clonefile: new inodes, a one-link database) has foreign records,
//! while an index-folder symlink to the selected index, two database symlinks to one file, a project
//! moved within one filesystem and a hard-linked database do not.
//! A detected reused PID is foreign regardless of those exemptions.
//! The `_at_path` forms that judge a holder at an explicit path (read, mark, test, and
//! `try_acquire_writer_lock_at_path_in` to take) take the caller's index folder name with its index identity
//! (None: the default folder); `try_acquire_writer_lock_at_path` passes None, and the root-based forms pass the
//! process's own folder, the same one their lock path (`writer_pid_path`) is in. `is_rebuild_in_progress_in` is
//! root-based too but takes the folder a request names (None: the default folder), never the process's own.
//! `rebuild_in_progress_in` reads the same folder.
//! `writer_pid_path_in` is the lock path in the folder a request names (None or blank: `writer_pid_path`'s).

mod decode_writer_lock;
mod index_identity;
mod is_foreign_lock_record;
pub mod is_rebuild_in_progress;
pub mod mark_writer_ready;
mod read_index_identity;
pub mod read_writer_lock;
mod rebuild_lock_file;
pub mod release_writer_lock;
mod set_writer_state_dir;
pub mod try_acquire_writer_lock;
mod writer_acquire;
mod writer_lock_file;
pub mod writer_lock_held_message;
mod writer_lock_info;
mod writer_lock_info_stamped;
pub mod writer_pid_path;
pub mod writer_pid_path_in;
mod is_foreign_lock_record_with_identity;
pub mod read_index_identity_at_database;
pub mod release_writer_lock_at_path;
pub mod try_acquire_writer_lock_at_path;
pub mod try_acquire_writer_lock_at_path_in;
pub mod read_writer_lock_at_path;
pub mod mark_writer_ready_at_path;
pub mod is_rebuild_in_progress_at_path;
pub mod is_rebuild_in_progress_in;
pub mod rebuild_in_progress;
pub mod rebuild_in_progress_in;
mod rebuild_kind_of_count;
pub mod with_rebuild_locks_at_database;
pub mod process_index_folder;
mod writer_lock_info_stamped_with_identity;
pub(crate) use is_foreign_lock_record_with_identity::is_foreign_lock_record_with_identity;
pub use read_index_identity_at_database::read_index_identity_at_database;
pub use release_writer_lock_at_path::release_writer_lock_at_path;
pub use try_acquire_writer_lock_at_path::try_acquire_writer_lock_at_path;
pub use try_acquire_writer_lock_at_path_in::try_acquire_writer_lock_at_path_in;
pub use read_writer_lock_at_path::read_writer_lock_at_path;
pub use mark_writer_ready_at_path::mark_writer_ready_at_path;
pub use is_rebuild_in_progress_at_path::is_rebuild_in_progress_at_path;
pub use is_rebuild_in_progress_in::is_rebuild_in_progress_in;
pub use rebuild_in_progress::RebuildInProgress;
pub use rebuild_in_progress_in::rebuild_in_progress_in;
use rebuild_kind_of_count::rebuild_kind_of_count;
pub use with_rebuild_locks_at_database::with_rebuild_locks_at_database;
pub use process_index_folder::process_index_folder;
pub use decode_writer_lock::decode_writer_lock;
pub use index_identity::IndexIdentity;
pub use is_foreign_lock_record::is_foreign_lock_record;
pub use is_rebuild_in_progress::is_rebuild_in_progress;
pub use mark_writer_ready::mark_writer_ready;
pub use read_index_identity::read_index_identity;
pub use read_writer_lock::read_writer_lock;
pub use rebuild_lock_file::REBUILD_LOCK_FILE;
pub use release_writer_lock::release_writer_lock;
pub use set_writer_state_dir::set_writer_state_dir;
pub use try_acquire_writer_lock::try_acquire_writer_lock;
pub use writer_acquire::WriterAcquire;
pub use writer_lock_file::WRITER_LOCK_FILE;
pub use writer_lock_held_message::writer_lock_held_message;
pub use writer_lock_info::WriterLockInfo;
pub use writer_pid_path::writer_pid_path;
pub use writer_pid_path_in::writer_pid_path_in;
#[cfg(test)]
mod decode_writer_lock_tests;
#[cfg(test)]
mod index_identity_tests;
#[cfg(test)]
mod is_foreign_lock_record_tests;
#[cfg(test)]
mod is_rebuild_in_progress_tests;
#[cfg(test)]
mod mark_writer_ready_tests;
#[cfg(test)]
mod read_index_identity_tests;
#[cfg(test)]
mod read_writer_lock_tests;
#[cfg(test)]
mod rebuild_lock_file_tests;
#[cfg(test)]
mod release_writer_lock_tests;
#[cfg(test)]
mod set_writer_state_dir_tests;
#[cfg(test)]
mod test_project;
#[cfg(test)]
mod test_lock_records;
#[cfg(test)]
mod try_acquire_writer_lock_tests;
#[cfg(test)]
mod writer_acquire_tests;
#[cfg(test)]
mod writer_lock_file_tests;
#[cfg(test)]
mod writer_lock_held_message_tests;
#[cfg(test)]
mod writer_lock_info_stamped_tests;
#[cfg(test)]
mod writer_lock_info_tests;
#[cfg(test)]
mod writer_pid_path_tests;
#[cfg(test)]
mod writer_pid_path_in_tests;
#[cfg(test)]
mod try_acquire_writer_lock_at_path_tests;
#[cfg(test)]
mod try_acquire_writer_lock_at_path_in_tests;
#[cfg(test)]
mod release_writer_lock_at_path_tests;
#[cfg(test)]
mod with_rebuild_locks_at_database_tests;
#[cfg(test)]
mod read_index_identity_at_database_tests;
#[cfg(test)]
mod writer_lock_info_stamped_with_identity_tests;
#[cfg(test)]
mod is_foreign_lock_record_with_identity_tests;
#[cfg(test)]
mod read_writer_lock_at_path_tests;
#[cfg(test)]
mod mark_writer_ready_at_path_tests;
#[cfg(test)]
mod is_rebuild_in_progress_at_path_tests;
#[cfg(test)]
mod is_rebuild_in_progress_in_tests;
#[cfg(test)]
mod rebuild_in_progress_in_tests;
#[cfg(test)]
mod rebuild_kind_of_count_tests;
