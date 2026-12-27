use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use super::layer_reader::LayerReader;
use super::sparse_context::sparse_context;
use super::{held_in_folder, HeldVerdict};
use crate::{Revision, Vcs};
use ::shared::{
    DirListing, FileMetadata, FileRead, FileRequest, FileSource, FileSourceError, UnnamedEntry,
};
use ::source_files::DiskFileSource;

type Commit = dyn Fn(Option<&Revision>, &mut dyn FnMut(&dyn FileSource)) + Send + Sync;

pub struct OwnedLayerFileSource {
    vcs: Arc<dyn Vcs + Send + Sync>,
    root: PathBuf,
    disk: Arc<dyn FileSource>,
    commit: Arc<Commit>,
    memo: Mutex<Option<Memo>>,
}

struct Memo {
    head: Option<Revision>,
    stamp: Vec<Option<FileMetadata>>,
    held: Arc<dyn Fn(&str) -> HeldVerdict + Send + Sync>,
}

fn sparse_patterns_stamp(vcs: &dyn Vcs, root: &Path) -> Vec<Option<FileMetadata>> {
    let top = sparse_context(vcs, root).0;
    Vcs::sparse_watch_paths(vcs, &top)
        .unwrap_or_default()
        .into_iter()
        .filter(|path| path.file_name().is_none_or(|name| name != "index"))
        .chain([top.join(".jj/working_copy/tree_state")])
        .map(|path| DiskFileSource.metadata(&path).ok())
        .collect()
}

fn no_reader() -> FileSourceError {
    FileSourceError::Io("commit source gave no reader".into())
}

impl OwnedLayerFileSource {
    pub fn new(
        vcs: Arc<dyn Vcs + Send + Sync>,
        root: PathBuf,
        disk: Arc<dyn FileSource>,
        commit: Arc<Commit>,
    ) -> Self {
        Self { vcs, root, disk, commit, memo: Mutex::new(None) }
    }

    fn with_reader<T>(&self, read: impl FnOnce(&LayerReader<'_>) -> T) -> Option<T> {
        let head = self.vcs.revision(&self.root).ok();
        let stamp = sparse_patterns_stamp(&*self.vcs, &self.root);
        let held = {
            let mut memo = self.memo.lock().unwrap_or_else(|e| e.into_inner());
            match memo.as_ref() {
                Some(saved) if saved.head == head && saved.stamp == stamp => saved.held.clone(),
                _ => memo
                    .insert(Memo {
                        head: head.clone(),
                        stamp,
                        held: Arc::new(held_in_folder(self.vcs.clone(), &self.root)),
                    })
                    .held
                    .clone(),
            }
        };
        let mut read = Some(read);
        let mut answer = None;
        (self.commit)(head.as_ref(), &mut |commit| {
            if let Some(read) = read.take() {
                answer = Some(read(&LayerReader {
                    disk: &*self.disk,
                    commit,
                    root: &self.root,
                    held: &*held,
                }));
            }
        });
        answer
    }
}

impl FileSource for OwnedLayerFileSource {
    fn read_files(
        &self,
        requests: &[FileRequest],
        limit: u64,
    ) -> Vec<Result<FileRead, FileSourceError>> {
        self.with_reader(|reader| reader.read_files(requests, limit))
            .unwrap_or_else(|| requests.iter().map(|_| Err(no_reader())).collect())
    }

    fn list_directory(&self, path: &Path) -> Result<DirListing, FileSourceError> {
        self.with_reader(|reader| reader.list_directory(path)).ok_or_else(no_reader)?
    }

    fn unnamed_paths(&self, path: &Path) -> Result<Vec<(UnnamedEntry, PathBuf)>, FileSourceError> {
        self.with_reader(|reader| reader.unnamed_paths(path)).ok_or_else(no_reader)?
    }

    fn is_dir(&self, path: &Path) -> bool {
        self.with_reader(|reader| reader.is_dir(path)).unwrap_or(false)
    }

    fn canonicalize(&self, path: &Path) -> Result<PathBuf, FileSourceError> {
        self.with_reader(|reader| reader.canonicalize(path)).ok_or_else(no_reader)?
    }

    fn metadata(&self, path: &Path) -> Result<FileMetadata, FileSourceError> {
        self.with_reader(|reader| reader.metadata(path)).ok_or_else(no_reader)?
    }

    fn symlink_metadata(&self, path: &Path) -> Result<FileMetadata, FileSourceError> {
        self.with_reader(|reader| reader.symlink_metadata(path)).ok_or_else(no_reader)?
    }

    fn read_link(&self, path: &Path) -> Result<PathBuf, FileSourceError> {
        self.with_reader(|reader| reader.read_link(path)).ok_or_else(no_reader)?
    }
}
