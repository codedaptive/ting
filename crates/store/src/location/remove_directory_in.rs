//! `remove_directory_in`: discard a project's data-directory entry for a given data-folder name, without following
//! a symlink.

use std::io;
use std::path::Path;

use super::index_dir_in::index_dir_in;

/// Remove the data directory `folder` names (as `CCTING_DIR` would carry it; see `database_path_in`)
/// recursively, or unlink a file or symlink in its place. A missing entry is already removed. A symlink's target
/// is never recursively deleted.
pub fn remove_directory_in(project_root: &Path, folder: Option<&str>) -> io::Result<()> {
    let path = index_dir_in(project_root, folder);
    let metadata = match std::fs::symlink_metadata(&path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    #[cfg(windows)]
    {
        use std::os::windows::fs::FileTypeExt;
        // Windows removes directory symlinks with RemoveDirectory, including dangling ones.
        if metadata.file_type().is_symlink_dir() {
            return std::fs::remove_dir(path);
        }
    }
    if metadata.is_dir() {
        std::fs::remove_dir_all(path)
    } else {
        std::fs::remove_file(path)
    }
}
