use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use ::shared::{
    DirListing, FileMetadata, FileRead, FileRequest, FileSource, FileSourceError, UnnamedEntry,
};

pub(super) struct RecordingSource<'a> {
    pub(super) inner: &'a dyn FileSource,
    pub(super) root: PathBuf,
    pub(super) read: Arc<Mutex<BTreeSet<String>>>,
}

impl FileSource for RecordingSource<'_> {
    fn read_files(
        &self,
        requests: &[FileRequest],
        limit: u64,
    ) -> Vec<Result<FileRead, FileSourceError>> {
        let results = self.inner.read_files(requests, limit);
        let mut read = self.read.lock().unwrap_or_else(PoisonError::into_inner);
        for (request, result) in requests.iter().zip(&results) {
            if matches!(result, Ok(FileRead { bytes: Some(_), .. })) {
                read.extend(recorded_path(&self.root, &request.path));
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

    fn dir_state(&self, path: &Path) -> ::shared::DirState {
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

fn recorded_path(root: &Path, path: &Path) -> Option<String> {
    let Ok(relative) = path.strip_prefix(root) else {
        return path.to_str().map(str::to_string);
    };
    relative
        .components()
        .map(|component| component.as_os_str().to_str())
        .collect::<Option<Vec<&str>>>()
        .map(|parts| parts.join("/"))
}
