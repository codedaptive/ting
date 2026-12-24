use std::fs::FileType;
use std::io;
use std::path::Path;

use super::{EntryRemoval, RemovalFailure, RemovalReport};

pub(super) fn remove_entry(
    removal: &dyn EntryRemoval,
    path: &Path,
    file_type: FileType,
    report: &mut RemovalReport,
) -> Result<(), RemovalFailure> {
    let removed = if file_type.is_dir() || is_directory_link(file_type) {
        removal.remove_dir(path)
    } else {
        removal.remove_file(path)
    };
    match removed {
        Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(RemovalFailure::at(path, &error)),
        _ => {}
    }
    if file_type.is_symlink() {
        report.unlinked.push(path.to_path_buf());
    }
    Ok(())
}

#[cfg(windows)]
fn is_directory_link(file_type: FileType) -> bool {
    use std::os::windows::fs::FileTypeExt;
    file_type.is_symlink_dir()
}

#[cfg(not(windows))]
fn is_directory_link(_: FileType) -> bool {
    false
}
