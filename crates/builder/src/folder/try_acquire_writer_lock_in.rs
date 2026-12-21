use std::io;
use std::path::Path;

use host_lock::writer::{
    read_index_identity_at_database, try_acquire_writer_lock, try_acquire_writer_lock_at_path_in,
    WriterAcquire,
};
use store::location::database_path_in;

use super::{is_absent, lock_path_in, named_folder};

const INIT_MODE: &str = "init";

fn missing(root: &Path) -> io::Error {
    io::Error::new(io::ErrorKind::NotFound, format!("{} does not exist", root.display()))
}

fn create_under_root(root: &Path, dir: &Path) -> io::Result<()> {
    match std::fs::create_dir(dir) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound && is_absent(root) => Err(missing(root)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => std::fs::create_dir_all(dir),
        Err(error) => Err(error),
    }
}

pub(crate) fn try_acquire_writer_lock_in(
    root: &Path,
    folder: Option<&str>,
    mode: &str,
    lock_file: &str,
) -> io::Result<WriterAcquire> {
    if is_absent(root) {
        return Err(missing(root));
    }
    let lock = lock_path_in(root, folder, lock_file);
    if let Some(parent) = lock.parent().filter(|_| mode != INIT_MODE) {
        create_under_root(root, parent)?;
        crate::seed::write_target_gitignore(parent)
            .map_err(|error| io::Error::other(error.to_string()))?;
    }
    let Some(name) = named_folder(folder) else {
        return try_acquire_writer_lock(root, mode, lock_file);
    };
    let db = database_path_in(root, Some(name));
    try_acquire_writer_lock_at_path_in(root, &lock, mode, Some(name), || {
        read_index_identity_at_database(&db)
    })
}
