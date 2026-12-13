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

pub use host_lock_index::*;
pub use host_lock_rebuild::is_rebuild_in_progress;
pub use host_lock_rebuild::is_rebuild_in_progress_at_path;
pub use host_lock_rebuild::is_rebuild_in_progress_in;
pub use host_lock_rebuild::rebuild_in_progress_in;
pub use host_lock_rebuild::with_rebuild_locks_at_database;
pub use host_lock_rebuild::REBUILD_LOCK_FILE;
pub use host_lock_rebuild::{rebuild_in_progress, RebuildInProgress};
pub use host_lock_writer::*;
