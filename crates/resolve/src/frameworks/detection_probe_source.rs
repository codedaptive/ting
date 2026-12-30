use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use ::shared::{
    DirListing, DirState, FileMetadata, FileRead, FileRequest, FileSource, FileSourceError,
    UnnamedEntry,
};

pub(super) struct DetectionProbeSource<'a> {
    pub(super) inner: &'a dyn FileSource,
    pub(super) unread: Arc<AtomicBool>,
}

impl FileSource for DetectionProbeSource<'_> {
    fn read_files(
        &self,
        requests: &[FileRequest],
        limit: u64,
    ) -> Vec<Result<FileRead, FileSourceError>> {
        self.inner.read_files(requests, limit)
    }

    fn read_file(&self, path: &Path, limit: u64) -> Result<FileRead, FileSourceError> {
        self.inner.read_file(path, limit)
    }

    fn list_directory(&self, path: &Path) -> Result<DirListing, FileSourceError> {
        self.inner.list_directory(path)
    }

    fn unnamed_paths(&self, path: &Path) -> Result<Vec<(UnnamedEntry, PathBuf)>, FileSourceError> {
        self.inner.unnamed_paths(path)
    }

    fn is_dir(&self, path: &Path) -> bool {
        self.dir_state(path) == DirState::Dir
    }

    fn dir_state(&self, path: &Path) -> DirState {
        let state = self.inner.dir_state(path);
        self.unread
            .fetch_or(state == DirState::NotRead, Ordering::Relaxed);
        state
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

    fn exists(&self, path: &Path) -> bool {
        self.inner.exists(path)
    }
}
