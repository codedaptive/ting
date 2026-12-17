use std::io;
use std::path::Path;

use host_lock::writer::{
    read_index_identity_at_database, try_acquire_writer_lock, try_acquire_writer_lock_at_path_in,
    WriterAcquire,
};
use store::location::database_path_in;

use super::{lock_path_in, named_folder, write_target_gitignore};

pub(crate) fn try_acquire_writer_lock_in(
    root: &Path,
    folder: Option<&str>,
    mode: &str,
    lock_file: &str,
) -> io::Result<WriterAcquire> {
    let already_held = super::read_writer_lock_in(root, folder, lock_file)
        .is_some_and(|holder| holder.pid == std::process::id());
    let result = match named_folder(folder) {
        None => try_acquire_writer_lock(root, mode, lock_file)?,
        Some(name) => {
            let lock = lock_path_in(root, folder, lock_file);
            let db = database_path_in(root, Some(name));
            try_acquire_writer_lock_at_path_in(root, &lock, mode, Some(name), || {
                read_index_identity_at_database(&db)
            })?
        }
    };
    let WriterAcquire::Acquired { pid_path, .. } = &result else {
        return Ok(result);
    };
    if let Some(parent) = pid_path.parent() {
        write_target_gitignore(parent).inspect_err(|_| {
            if !already_held {
                super::release_writer_lock_in(root, folder, lock_file);
            }
        })?;
    }
    Ok(result)
}
