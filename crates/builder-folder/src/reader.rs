use crate::folder::{lock_path_in, named_folder};
use host_lock_rebuild::{is_rebuild_in_progress, is_rebuild_in_progress_at_path, REBUILD_LOCK_FILE};
use host_lock_index::read_index_identity_at_database;
use host_lock_writer::{read_writer_lock, read_writer_lock_at_path, WriterLockInfo};
use std::path::Path;
use store_location::database_path_in;

/// For the default folder, host_lock's `read_writer_lock`. For a named folder, host_lock's `read_writer_lock_at_path`
/// on that folder's lock file, a record judged foreign (copied index, reused PID) against that folder's database
/// identity read as None.
pub fn read_writer_lock_in(root: &Path, folder: Option<&str>, lock_file: &str) -> Option<WriterLockInfo> {
    let Some(name) = named_folder(folder) else {
        return read_writer_lock(root, lock_file);
    };
    read_writer_lock_at_path(root, &lock_path_in(root, folder, lock_file), Some(name), || {
        read_index_identity_at_database(&database_path_in(root, Some(name)))
    })
}

/// For the default folder, host_lock's `is_rebuild_in_progress`. For a named folder, host_lock's
/// `is_rebuild_in_progress_at_path` on that folder's `rebuild.pid`, its record judged (copied index, reused PID)
/// against that folder's database identity.
pub fn is_rebuild_in_progress_in(root: &Path, folder: Option<&str>) -> bool {
    let Some(name) = named_folder(folder) else {
        return is_rebuild_in_progress(root);
    };
    is_rebuild_in_progress_at_path(root, &lock_path_in(root, folder, REBUILD_LOCK_FILE), Some(name), || {
        read_index_identity_at_database(&database_path_in(root, Some(name)))
    })
}
