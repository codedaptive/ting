use std::path::{Path, PathBuf};

use super::{DirListing, DirState, FileMetadata, FileRead, FileRequest, FileSourceError, UnnamedEntry};

pub trait FileSource: Send + Sync {
    fn read_files(&self, requests: &[FileRequest], limit: u64) -> Vec<Result<FileRead, FileSourceError>>;

    fn read_file(&self, path: &Path, limit: u64) -> Result<FileRead, FileSourceError> {
        let request = FileRequest {
            path: path.to_path_buf(),
            size: None,
        };
        self.read_files(&[request], limit)
            .pop()
            .ok_or_else(|| FileSourceError::Io("read_files returned no result".into()))?
    }

    fn list_directory(&self, path: &Path) -> Result<DirListing, FileSourceError>;

    fn unnamed_paths(&self, path: &Path) -> Result<Vec<(UnnamedEntry, PathBuf)>, FileSourceError>;

    fn is_dir(&self, path: &Path) -> bool;

    fn dir_state(&self, path: &Path) -> DirState {
        if self.is_dir(path) {
            DirState::Dir
        } else {
            DirState::NotDir
        }
    }

    fn canonicalize(&self, path: &Path) -> Result<PathBuf, FileSourceError>;

    fn metadata(&self, path: &Path) -> Result<FileMetadata, FileSourceError>;

    fn symlink_metadata(&self, path: &Path) -> Result<FileMetadata, FileSourceError>;

    fn read_link(&self, path: &Path) -> Result<PathBuf, FileSourceError>;

    fn exists(&self, path: &Path) -> bool {
        matches!(self.metadata(path), Ok(_) | Err(FileSourceError::NotAFile))
    }
}
