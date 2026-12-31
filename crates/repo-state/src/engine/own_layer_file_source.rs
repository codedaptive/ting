use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::layer_reader::LayerReader;
use super::{held_in_folder, held_prefixes_in_folder, HeldVerdict};
use crate::Vcs;
use ::shared::{
    DirListing, DirState, FileMetadata, FileRead, FileRequest, FileSource, FileSourceError, UnnamedEntry,
};

pub struct OwnLayerFileSource<'a> {
    disk: Arc<dyn FileSource + 'a>,
    commit: Arc<dyn FileSource + 'a>,
    root: PathBuf,
    held: Box<dyn Fn(&str) -> HeldVerdict + Send + Sync + 'a>,
    held_prefixes: Box<dyn Fn(&str) -> Option<Vec<String>> + Send + Sync + 'a>,
}

impl<'a> OwnLayerFileSource<'a> {
    pub fn new<V: Vcs + Sync + ?Sized>(
        vcs: &'a V,
        root: &Path,
        disk: Arc<dyn FileSource + 'a>,
        commit: Arc<dyn FileSource + 'a>,
    ) -> Self {
        Self {
            disk,
            commit,
            root: root.to_path_buf(),
            held: Box::new(held_in_folder(vcs, root)),
            held_prefixes: Box::new(held_prefixes_in_folder(vcs, root)),
        }
    }

    fn reader(&self) -> LayerReader<'_> {
        LayerReader {
            disk: self.disk.as_ref(),
            commit: self.commit.as_ref(),
            root: &self.root,
            held: self.held.as_ref(),
            held_prefixes: self.held_prefixes.as_ref(),
        }
    }
}

impl FileSource for OwnLayerFileSource<'_> {
    fn read_files(
        &self,
        requests: &[FileRequest],
        limit: u64,
    ) -> Vec<Result<FileRead, FileSourceError>> {
        self.reader().read_files(requests, limit)
    }

    fn list_directory(&self, path: &Path) -> Result<DirListing, FileSourceError> {
        self.reader().list_directory(path)
    }

    fn unnamed_paths(&self, path: &Path) -> Result<Vec<(UnnamedEntry, PathBuf)>, FileSourceError> {
        self.reader().unnamed_paths(path)
    }

    fn is_dir(&self, path: &Path) -> bool {
        self.reader().is_dir(path)
    }

    fn dir_state(&self, path: &Path) -> DirState {
        self.reader().dir_state(path)
    }

    fn canonicalize(&self, path: &Path) -> Result<PathBuf, FileSourceError> {
        self.reader().canonicalize(path)
    }

    fn metadata(&self, path: &Path) -> Result<FileMetadata, FileSourceError> {
        self.reader().metadata(path)
    }

    fn symlink_metadata(&self, path: &Path) -> Result<FileMetadata, FileSourceError> {
        self.reader().symlink_metadata(path)
    }

    fn read_link(&self, path: &Path) -> Result<PathBuf, FileSourceError> {
        self.reader().read_link(path)
    }
}
