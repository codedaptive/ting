use std::path::{Path, PathBuf};

use ::shared::test_support::MemoryFileSource;
use ::shared::{DirListing, FileMetadata, FileRead, FileRequest, FileSource, FileSourceError, UnnamedEntry};

pub(super) struct FailingFileSource {
    pub(super) inner: MemoryFileSource,
    pub(super) unlistable: Vec<PathBuf>,
    pub(super) unnamed_fails: bool,
}

impl FileSource for FailingFileSource {
    fn read_files(&self, requests: &[FileRequest], limit: u64) -> Vec<Result<FileRead, FileSourceError>> {
        self.inner.read_files(requests, limit)
    }

    fn list_directory(&self, path: &Path) -> Result<DirListing, FileSourceError> {
        if self.unlistable.iter().any(|folder| folder == path) {
            return Err(FileSourceError::Io("list_directory failed".into()));
        }
        self.inner.list_directory(path)
    }

    fn unnamed_paths(&self, path: &Path) -> Result<Vec<(UnnamedEntry, PathBuf)>, FileSourceError> {
        if self.unnamed_fails {
            return Err(FileSourceError::Io("unnamed_paths failed".into()));
        }
        self.inner.unnamed_paths(path)
    }

    fn is_dir(&self, path: &Path) -> bool {
        self.inner.is_dir(path)
    }

    fn canonicalize(&self, path: &Path) -> Result<PathBuf, FileSourceError> {
        self.inner.canonicalize(path)
    }

    fn metadata(&self, path: &Path) -> Result<FileMetadata, FileSourceError> {
        self.inner.metadata(path)
    }

    fn symlink_metadata(&self, path: &Path) -> Result<FileMetadata, FileSourceError> {
        self.inner.symlink_metadata(path)
    }

    fn read_link(&self, path: &Path) -> Result<PathBuf, FileSourceError> {
        self.inner.read_link(path)
    }
}
