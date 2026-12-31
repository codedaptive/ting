use std::path::{Path, PathBuf};
use std::sync::Mutex;

use ::shared::{
    DirListing, DirState, FileMetadata, FileRead, FileRequest, FileSource, FileSourceError,
    UnnamedEntry,
};

#[derive(Default)]
pub struct DirectorySource {
    pub(crate) reads: Mutex<Vec<PathBuf>>,
}

impl FileSource for DirectorySource {
    fn read_files(&self, _: &[FileRequest], _: u64) -> Vec<Result<FileRead, FileSourceError>> {
        panic!("unexpected read")
    }

    fn list_directory(&self, _: &Path) -> Result<DirListing, FileSourceError> {
        panic!("unexpected listing")
    }

    fn unnamed_paths(&self, _: &Path) -> Result<Vec<(UnnamedEntry, PathBuf)>, FileSourceError> {
        panic!("unexpected listing")
    }

    fn is_dir(&self, path: &Path) -> bool {
        self.dir_state(path) == DirState::Dir
    }

    fn dir_state(&self, path: &Path) -> DirState {
        self.reads.lock().unwrap().push(path.to_path_buf());
        match path.file_name().and_then(|name| name.to_str()) {
            Some("dir") => DirState::Dir,
            Some("unread") => DirState::NotRead,
            _ => DirState::NotDir,
        }
    }

    fn canonicalize(&self, _: &Path) -> Result<PathBuf, FileSourceError> {
        panic!("unexpected canonicalize")
    }

    fn metadata(&self, _: &Path) -> Result<FileMetadata, FileSourceError> {
        panic!("unexpected metadata")
    }

    fn symlink_metadata(&self, _: &Path) -> Result<FileMetadata, FileSourceError> {
        panic!("unexpected metadata")
    }

    fn read_link(&self, _: &Path) -> Result<PathBuf, FileSourceError> {
        panic!("unexpected link")
    }
}
