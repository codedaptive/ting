use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::disk_metadata::disk_metadata;
use super::link_error::link_error;
use crate::limits::{open_source, read_bounded_with};
use ::shared::{DirEntry, DirListing, EntryKind, FileMetadata, FileRead, FileRequest, FileSourceError, LinkTarget, UnnamedEntry};

#[derive(Debug, Clone, Copy, Default)]
pub struct DiskFileSource;

impl ::shared::FileSource for DiskFileSource {
    fn read_files(&self, requests: &[FileRequest], limit: u64) -> Vec<Result<FileRead, FileSourceError>> {
        requests.iter().map(|request| {
            if let Some(size) = request.size.filter(|&n| n > limit) {
                return Ok(FileRead { path: request.path.clone(), size, modified_at: None, bytes: None });
            }
            read_bounded_with(&request.path, limit, open_source).map_err(|error| match error.kind() {
                io::ErrorKind::InvalidInput => FileSourceError::NotAFile,
                _ => path_error(error),
            })
        }).collect()
    }

    fn list_directory(&self, path: &Path) -> Result<DirListing, FileSourceError> {
        let mut listing = DirListing::default();
        let unnamed = read_directory(path, |entry| listing.entries.push(entry))?;
        listing.entries.sort();
        listing.unnamed = unnamed.into_iter().map(|(entry, _)| entry).collect();
        Ok(listing)
    }

    fn unnamed_paths(&self, path: &Path) -> Result<Vec<(UnnamedEntry, PathBuf)>, FileSourceError> {
        read_directory(path, |_| {})
    }

    fn is_dir(&self, path: &Path) -> bool {
        fs::metadata(path).is_ok_and(|m| m.is_dir())
    }

    fn canonicalize(&self, path: &Path) -> Result<PathBuf, FileSourceError> {
        fs::canonicalize(path).map_err(directory_error)
    }

    fn metadata(&self, path: &Path) -> Result<FileMetadata, FileSourceError> {
        disk_metadata(fs::metadata(path).map_err(path_error)?)
    }

    fn symlink_metadata(&self, path: &Path) -> Result<FileMetadata, FileSourceError> {
        let mut metadata = disk_metadata(fs::symlink_metadata(path).map_err(directory_error)?)?;
        if metadata.kind == EntryKind::Symlink {
            metadata.size = fs::read_link(path).map_err(directory_error)?.as_os_str().len() as u64;
        }
        Ok(metadata)
    }

    fn read_link(&self, path: &Path) -> Result<PathBuf, FileSourceError> {
        fs::read_link(path).map_err(|error| {
            link_error(error, || fs::symlink_metadata(path).is_ok_and(|m| !m.file_type().is_symlink()))
        })
    }
}

fn read_directory(
    path: &Path,
    mut named: impl FnMut(DirEntry),
) -> Result<Vec<(UnnamedEntry, PathBuf)>, FileSourceError> {
    let mut unnamed = Vec::new();
    for entry in fs::read_dir(path).map_err(directory_error)?.flatten() {
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        let kind = entry_kind(file_type);
        match entry.file_name().into_string() {
            Ok(name) => named(DirEntry { name, kind }),
            Err(name) => {
                let raw = path.join(&name);
                unnamed.push((unnamed_entry(raw.clone(), kind, name.to_string_lossy().into_owned()), raw));
            }
        }
    }
    unnamed.sort();
    Ok(unnamed)
}

fn unnamed_entry(mut path: PathBuf, kind: EntryKind, lossy_name: String) -> UnnamedEntry {
    let target = (kind == EntryKind::Symlink).then(|| {
        let followed = fs::metadata(&path).and_then(|metadata| {
            if metadata.is_file() {
                path = fs::canonicalize(&path)?;
            }
            Ok(entry_kind(metadata.file_type()))
        });
        match followed {
            Ok(kind) => LinkTarget::Followed(kind),
            Err(error) => match error.kind() {
                io::ErrorKind::NotFound | io::ErrorKind::NotADirectory => LinkTarget::Broken,
                _ => LinkTarget::CannotFollow,
            },
        }
    });
    UnnamedEntry {
        lossy_name,
        kind,
        extension: path.extension().map(|ext| ext.as_encoded_bytes().to_vec()),
        target,
    }
}

pub(super) fn entry_kind(kind: fs::FileType) -> EntryKind {
    if kind.is_symlink() {
        EntryKind::Symlink
    } else if kind.is_dir() {
        EntryKind::Directory
    } else if kind.is_file() {
        EntryKind::File
    } else {
        EntryKind::Other
    }
}

fn path_error(error: io::Error) -> FileSourceError {
    match error.kind() {
        io::ErrorKind::NotFound => FileSourceError::NotFound,
        _ => FileSourceError::Io(error.to_string()),
    }
}

pub(super) fn directory_error(error: io::Error) -> FileSourceError {
    match error.kind() {
        io::ErrorKind::NotADirectory => FileSourceError::NotADirectory,
        _ => path_error(error),
    }
}
