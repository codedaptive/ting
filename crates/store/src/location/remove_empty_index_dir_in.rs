use std::io;
use std::path::Path;

use super::{index_dir_in, EntryRemoval, RemovalFailure};

pub fn remove_empty_index_dir_in(
    removal: &dyn EntryRemoval,
    project_root: &Path,
    folder: Option<&str>,
) -> Result<bool, RemovalFailure> {
    let dir = index_dir_in(project_root, folder);
    let removed = std::fs::symlink_metadata(&dir).and_then(|metadata| {
        if !metadata.is_dir() {
            return Ok(false);
        }
        removal.remove_dir(&dir).map(|()| true)
    });
    match removed {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        other => other.map_err(|error| RemovalFailure::at(&dir, &error)),
    }
}
