use std::path::{Path, PathBuf, MAIN_SEPARATOR};
use std::sync::Arc;

use super::{held_in_folder, HeldVerdict};
use crate::Vcs;
use ::shared::{
    DirEntry, DirListing, EntryKind, FileMetadata, FileRead, FileRequest, FileSource,
    FileSourceError, UnnamedEntry,
};

pub struct OwnLayerFileSource<'a> {
    disk: Arc<dyn FileSource + 'a>,
    commit: Arc<dyn FileSource + 'a>,
    root: PathBuf,
    held: Box<dyn Fn(&str) -> HeldVerdict + Send + Sync + 'a>,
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
        }
    }

    fn relative(&self, path: &Path) -> Option<String> {
        let rel = path.strip_prefix(&self.root).ok()?.to_str()?;
        Some(rel.replace(MAIN_SEPARATOR, "/"))
    }

    fn left_out(&self, rel: &str) -> bool {
        match (self.held)(rel) {
            HeldVerdict::NotHeld => true,
            HeldVerdict::Held => false,
            // Chose: HeldVerdict::Unknown reads disk: what the folder holds; nothing is invented from the commit (Coord pick).
            HeldVerdict::Unknown => false,
        }
    }

    fn reads_commit(&self, path: &Path) -> bool {
        self.relative(path).is_some_and(|rel| self.left_out(&rel))
    }

    fn source(&self, path: &Path) -> &(dyn FileSource + 'a) {
        if self.reads_commit(path) {
            &*self.commit
        } else {
            &*self.disk
        }
    }
}

impl FileSource for OwnLayerFileSource<'_> {
    fn read_files(
        &self,
        requests: &[FileRequest],
        limit: u64,
    ) -> Vec<Result<FileRead, FileSourceError>> {
        let mut disk = Vec::new();
        let mut commit = Vec::new();
        let mut routes = Vec::with_capacity(requests.len());
        for request in requests {
            let reads_commit = self.reads_commit(&request.path);
            let batch = if reads_commit { &mut commit } else { &mut disk };
            batch.push(request.clone());
            routes.push(reads_commit);
        }
        let mut disk = self.disk.read_files(&disk, limit).into_iter();
        let mut commit = self.commit.read_files(&commit, limit).into_iter();
        routes
            .into_iter()
            .map(|reads_commit| {
                let results = if reads_commit { &mut commit } else { &mut disk };
                results.next().unwrap_or_else(|| {
                    Err(FileSourceError::Io("read_files returned too few results".into()))
                })
            })
            .collect()
    }

    fn list_directory(&self, path: &Path) -> Result<DirListing, FileSourceError> {
        let Some(rel) = self.relative(path) else {
            return self.disk.list_directory(path);
        };
        let disk = self.disk.list_directory(path);
        let commit = self.commit.list_directory(path);
        let folder = if rel.is_empty() { rel.clone() } else { format!("{rel}/") };
        let (disk, commit, unnamed) = if self.left_out(&folder) {
            (disk.unwrap_or_default().entries, commit?.entries, Vec::new())
        } else {
            let disk = disk?;
            (disk.entries, commit.unwrap_or_default().entries, disk.unnamed)
        };
        let child_left_out = |entry: &DirEntry| {
            let mut child = if rel.is_empty() {
                entry.name.clone()
            } else {
                format!("{rel}/{}", entry.name)
            };
            if entry.kind == EntryKind::Directory {
                child.push('/');
            }
            self.left_out(&child)
        };
        let mut entries: Vec<DirEntry> = disk
            .into_iter()
            .filter(|entry| !child_left_out(entry))
            .chain(commit.into_iter().filter(|entry| child_left_out(entry)))
            .collect();
        entries.sort();
        entries.dedup();
        Ok(DirListing { entries, unnamed })
    }

    fn unnamed_paths(&self, path: &Path) -> Result<Vec<(UnnamedEntry, PathBuf)>, FileSourceError> {
        self.source(path).unnamed_paths(path)
    }

    fn is_dir(&self, path: &Path) -> bool {
        self.source(path).is_dir(path)
    }

    fn canonicalize(&self, path: &Path) -> Result<PathBuf, FileSourceError> {
        self.source(path).canonicalize(path)
    }

    fn metadata(&self, path: &Path) -> Result<FileMetadata, FileSourceError> {
        self.source(path).metadata(path)
    }

    fn symlink_metadata(&self, path: &Path) -> Result<FileMetadata, FileSourceError> {
        self.source(path).symlink_metadata(path)
    }

    fn read_link(&self, path: &Path) -> Result<PathBuf, FileSourceError> {
        self.source(path).read_link(path)
    }
}
