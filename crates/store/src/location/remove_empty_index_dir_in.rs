use std::io;
use std::path::Path;

use super::remove_entry::remove_entry;
use super::{index_dir_in, EntryRemoval, RemovalFailure, RemovalReport};

pub fn remove_empty_index_dir_in(
    removal: &dyn EntryRemoval,
    project_root: &Path,
    folder: Option<&str>,
) -> Result<bool, RemovalFailure> {
    let dir = index_dir_in(project_root, folder);
    let file_type = match std::fs::symlink_metadata(&dir) {
        Ok(metadata) => metadata.file_type(),
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(RemovalFailure::at(&dir, &error)),
    };
    if !file_type.is_dir() && !file_type.is_symlink() {
        return Ok(false);
    }
    remove_entry(removal, &dir, file_type, &mut RemovalReport::default())?;
    Ok(true)
}
