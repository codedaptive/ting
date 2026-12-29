use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use super::jj_tree_state_path::jj_tree_state_path;
use super::layer_reader::LayerReader;
use super::sparse_context::sparse_context;
use super::{held_in_folder, held_prefixes_in_folder, HeldVerdict, SparseNotRead};
use crate::{Revision, Vcs};
use ::shared::{
    DirListing, DirState, FileMetadata, FileRead, FileRequest, FileSource, FileSourceError, UnnamedEntry,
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
    held_prefixes: Arc<dyn Fn(&str) -> Option<Vec<String>> + Send + Sync>,
}

fn sparse_patterns_stamp(vcs: &dyn Vcs, root: &Path) -> Option<Vec<Option<FileMetadata>>> {
    let (top, _) = sparse_context(vcs, root)?;
    Some(
        Vcs::sparse_watch_paths(vcs, &top)
            .unwrap_or_default()
            .into_iter()
            .filter(|path| path.file_name().is_none_or(|name| name != "index"))
            .chain([jj_tree_state_path(&top)])
            .map(|path| DiskFileSource.metadata(&path).ok())
            .collect(),
    )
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

    fn with_reader<T>(&self, read: impl FnOnce(&LayerReader<'_>) -> T) -> Result<T, FileSourceError> {
        let head = self.vcs.revision(&self.root).ok();
        let stamp = sparse_patterns_stamp(&*self.vcs, &self.root);
        let (held, held_prefixes) = {
            let mut memo = self.memo.lock().unwrap_or_else(|e| e.into_inner());
            let Some(stamp) = stamp else {
                *memo = None;
                return Err(SparseNotRead.into());
            };
            if memo.as_ref().is_none_or(|saved| saved.head != head || saved.stamp != stamp) {
                *memo = None;
            }
            let saved = memo.get_or_insert_with(|| Memo {
                head: head.clone(),
                stamp,
                held: Arc::new(held_in_folder(self.vcs.clone(), &self.root)),
                held_prefixes: Arc::new(held_prefixes_in_folder(self.vcs.clone(), &self.root)),
            });
            (saved.held.clone(), saved.held_prefixes.clone())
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
                    held_prefixes: &*held_prefixes,
                }));
            }
        });
        answer.ok_or_else(no_reader)
    }
}

impl FileSource for OwnedLayerFileSource {
    fn read_files(
        &self,
        requests: &[FileRequest],
        limit: u64,
    ) -> Vec<Result<FileRead, FileSourceError>> {
        self.with_reader(|reader| reader.read_files(requests, limit))
            .unwrap_or_else(|error| requests.iter().map(|_| Err(error.clone())).collect())
    }

    fn list_directory(&self, path: &Path) -> Result<DirListing, FileSourceError> {
        self.with_reader(|reader| reader.list_directory(path))?
    }

    fn unnamed_paths(&self, path: &Path) -> Result<Vec<(UnnamedEntry, PathBuf)>, FileSourceError> {
        self.with_reader(|reader| reader.unnamed_paths(path))?
    }

    fn is_dir(&self, path: &Path) -> bool {
        self.with_reader(|reader| reader.is_dir(path)).unwrap_or(false)
    }

    fn dir_state(&self, path: &Path) -> DirState {
        self.with_reader(|reader| reader.dir_state(path)).unwrap_or(DirState::NotRead)
    }

    fn canonicalize(&self, path: &Path) -> Result<PathBuf, FileSourceError> {
        self.with_reader(|reader| reader.canonicalize(path))?
    }

    fn metadata(&self, path: &Path) -> Result<FileMetadata, FileSourceError> {
        self.with_reader(|reader| reader.metadata(path))?
    }

    fn symlink_metadata(&self, path: &Path) -> Result<FileMetadata, FileSourceError> {
        self.with_reader(|reader| reader.symlink_metadata(path))?
    }

    fn read_link(&self, path: &Path) -> Result<PathBuf, FileSourceError> {
        self.with_reader(|reader| reader.read_link(path))?
    }
}
