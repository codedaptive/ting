use std::path::{Path, PathBuf};

use super::left_out_batch::LeftOutBatch;
use ::shared::{
    DirListing, DirState, FileMetadata, FileRead, FileRequest, FileSource, FileSourceError, UnnamedEntry,
};

impl FileSource for LeftOutBatch<'_> {
    fn read_files(&self, requests: &[FileRequest], limit: u64) -> Vec<Result<FileRead, FileSourceError>> {
        if self.positions.is_empty() {
            return self.inner.read_files(requests, limit);
        }
        let mut results = Vec::with_capacity(requests.len());
        let mut other = Vec::new();
        let mut other_at = Vec::new();
        for request in requests {
            if let Some(&(id, index)) = self.positions.get(&request.path) {
                results.push(self.read_window(id, index, request, limit));
            } else {
                other_at.push(results.len());
                other.push(request.clone());
                results.push(Err(FileSourceError::NotFound));
            }
        }
        if !other.is_empty() {
            for (index, result) in other_at.into_iter().zip(self.inner.read_files(&other, limit)) {
                results[index] = result;
            }
        }
        results
    }

    fn list_directory(&self, path: &Path) -> Result<DirListing, FileSourceError> {
        self.inner.list_directory(path)
    }

    fn unnamed_paths(&self, path: &Path) -> Result<Vec<(UnnamedEntry, PathBuf)>, FileSourceError> {
        self.inner.unnamed_paths(path)
    }

    fn is_dir(&self, path: &Path) -> bool {
        self.inner.is_dir(path)
    }

    fn dir_state(&self, path: &Path) -> DirState {
        self.inner.dir_state(path)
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
