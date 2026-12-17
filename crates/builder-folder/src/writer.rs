use crate::folder::{lock_path_in, named_folder};
use host_lock_writer::{
    mark_writer_ready, mark_writer_ready_at_path, release_writer_lock, release_writer_lock_at_path,
    try_acquire_writer_lock, try_acquire_writer_lock_at_path_in, WriterAcquire, WRITER_LOCK_FILE,
};
use host_lock_index::read_index_identity_at_database;
use std::io;
use std::path::Path;
use store_location::database_path_in;

/// For the default folder, host_lock's `try_acquire_writer_lock`. For a named folder, host_lock's
/// `try_acquire_writer_lock_at_path_in` on that folder's lock file, its record stamped with, and a holder judged
/// (copied index, reused PID) against, that folder's database identity. An error when the folder cannot be created
/// or the lock cannot be written.
pub fn try_acquire_writer_lock_in(
    root: &Path,
    folder: Option<&str>,
    mode: &str,
    lock_file: &str,
) -> io::Result<WriterAcquire> {
    let Some(name) = named_folder(folder) else {
        return try_acquire_writer_lock(root, mode, lock_file);
    };
    let db = database_path_in(root, Some(name));
    try_acquire_writer_lock_at_path_in(root, &lock_path_in(root, folder, lock_file), mode, Some(name), || {
        read_index_identity_at_database(&db)
    })
}

/// For the default folder, host_lock's `mark_writer_ready`. For a named folder, host_lock's
/// `mark_writer_ready_at_path` on that folder's `writer.pid`, its record judged (copied index, reused PID) against
/// that folder's database identity.
pub fn mark_writer_ready_in(root: &Path, folder: Option<&str>) -> io::Result<()> {
    let Some(name) = named_folder(folder) else {
        return mark_writer_ready(root);
    };
    mark_writer_ready_at_path(root, &lock_path_in(root, folder, WRITER_LOCK_FILE), Some(name), || {
        read_index_identity_at_database(&database_path_in(root, Some(name)))
    })
}

/// Removes `lock_file` of `root` in `folder` when its record is this process's: host_lock's
/// `release_writer_lock_at_path` on `lock_path_in` for a named folder, its `release_writer_lock` for the default one.
pub fn release_writer_lock_in(root: &Path, folder: Option<&str>, lock_file: &str) {
    match named_folder(folder) {
        Some(_) => release_writer_lock_at_path(&lock_path_in(root, folder, lock_file)),
        None => release_writer_lock(root, lock_file),
    }
}
