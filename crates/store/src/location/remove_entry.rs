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
    let removed = is_directory_entry(path, file_type).and_then(|is_directory| {
        if is_directory {
            removal.remove_dir(path)
        } else {
            removal.remove_file(path)
        }
    });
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
fn is_directory_entry(path: &Path, file_type: FileType) -> io::Result<bool> {
    use std::os::windows::fs::MetadataExt;
    const FILE_ATTRIBUTE_DIRECTORY: u32 = 0x10;
    if !file_type.is_symlink() {
        return Ok(file_type.is_dir());
    }
    Ok(std::fs::symlink_metadata(path)?.file_attributes() & FILE_ATTRIBUTE_DIRECTORY != 0)
}

#[cfg(not(windows))]
fn is_directory_entry(_: &Path, file_type: FileType) -> io::Result<bool> {
    Ok(file_type.is_dir())
}
