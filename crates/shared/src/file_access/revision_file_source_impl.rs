use std::path::{Path, PathBuf};

use ccvcslib::{RevisionEntryKind as Kind, Vcs};
use crate::{DirListing, DirState, EntryKind, FileMetadata, FileRead, FileRequest, FileSource, FileSourceError, UnnamedEntry};
use super::held_paths::HeldPaths;
use super::revision_canonical::revision_canonical;
use super::revision_children::revision_children;
use super::revision_ends_in_separator::revision_ends_in_separator;
use super::revision_file_source::RevisionFileSource;
use super::revision_kind::revision_kind;
use super::revision_place::RevisionPlace::{Held, LeftOut, Outside};
use super::revision_read::revision_read;
use super::revision_read_link::revision_read_link;
use super::revision_size::revision_size;
use super::revision_symlink_metadata::revision_symlink_metadata;

impl<V: Vcs + Sync + ?Sized> FileSource for RevisionFileSource<'_, V> {
    fn read_files(&self, requests: &[FileRequest], limit: u64) -> Vec<Result<FileRead, FileSourceError>> {
        let places: Vec<_> = requests.iter().map(|request| self.place(&request.path)).collect();
        let mut results = vec![Err(FileSourceError::NotFound); requests.len()];
        let (mut held, mut held_at) = (Vec::new(), Vec::new());
        let (mut left_out, mut left_out_at) = (Vec::new(), Vec::new());
        for (index, (request, place)) in requests.iter().zip(&places).enumerate() {
            match place {
                Err(error) => results[index] = Err(error.clone()),
                Ok(Outside(_) | Held(..)) => {
                    held.push(request.clone());
                    held_at.push(index);
                }
                Ok(LeftOut(rel)) => {
                    left_out.push((request, rel.as_slice()));
                    left_out_at.push(index);
                }
            }
        }
        if let Some(HeldPaths { source, .. }) = self.held.filter(|_| !held.is_empty()) {
            for (index, result) in held_at.into_iter().zip(source.read_files(&held, limit)) {
                results[index] = result;
            }
        }
        if !left_out.is_empty() {
            let read = revision_read(self.vcs, self.root, &self.entries(), &left_out, limit);
            for (index, result) in left_out_at.into_iter().zip(read) {
                results[index] = result;
            }
        }
        results
    }

    fn list_directory(&self, path: &Path) -> Result<DirListing, FileSourceError> {
        let (entries, unnamed) = match self.place(path)? {
            Outside(source) => return source.list_directory(path),
            Held(source, rel) => revision_children(self, path, &rel, Some(source))?,
            LeftOut(rel) => revision_children(self, path, &rel, None)?,
        };
        Ok(DirListing { entries, unnamed: unnamed.into_iter().map(|(entry, _)| entry).collect() })
    }

    fn unnamed_paths(&self, path: &Path) -> Result<Vec<(UnnamedEntry, PathBuf)>, FileSourceError> {
        let (_, unnamed) = match self.place(path)? {
            Outside(source) => return source.unnamed_paths(path),
            Held(source, rel) => revision_children(self, path, &rel, Some(source))?,
            LeftOut(rel) => revision_children(self, path, &rel, None)?,
        };
        Ok(unnamed)
    }

    fn is_dir(&self, path: &Path) -> bool {
        match self.place(path) {
            Err(_) => false,
            Ok(Outside(source) | Held(source, _)) => source.is_dir(path),
            Ok(LeftOut(rel)) => {
                self.entries().is_ok_and(|entries| revision_kind(entries, &rel) == Some(Kind::Folder))
            }
        }
    }

    fn dir_state(&self, path: &Path) -> DirState {
        match self.place(path) {
            Err(_) => DirState::NotDir,
            Ok(Outside(source) | Held(source, _)) => source.dir_state(path),
            Ok(LeftOut(rel)) => match self.entries() {
                Err(_) => DirState::NotRead,
                Ok(entries) if revision_kind(entries, &rel) == Some(Kind::Folder) => DirState::Dir,
                Ok(_) => DirState::NotDir,
            },
        }
    }

    fn canonicalize(&self, path: &Path) -> Result<PathBuf, FileSourceError> {
        match self.place(path)? {
            Outside(source) | Held(source, _) => source.canonicalize(path),
            LeftOut(rel) => revision_canonical(self.entries()?, self.root, &rel, self.held.map(|held| held.source)),
        }
    }

    fn metadata(&self, path: &Path) -> Result<FileMetadata, FileSourceError> {
        let rel = match self.place(path)? {
            Outside(source) | Held(source, _) => return source.metadata(path),
            LeftOut(rel) => rel,
        };
        let entries = self.entries()?;
        let (kind, size) = match revision_kind(entries, &rel).ok_or(FileSourceError::NotFound)? {
            Kind::Folder => (EntryKind::Directory, 0),
            Kind::File | Kind::ExecutableFile => (EntryKind::File, revision_size(entries, &rel)?),
            _ => return Err(FileSourceError::NotAFile),
        };
        Ok(FileMetadata { kind, size, modified_at: None, identity: None })
    }

    fn symlink_metadata(&self, path: &Path) -> Result<FileMetadata, FileSourceError> {
        match self.place(path)? {
            Outside(source) | Held(source, _) => source.symlink_metadata(path),
            LeftOut(rel) => revision_symlink_metadata(self.entries()?, &rel, revision_ends_in_separator(path)),
        }
    }

    fn read_link(&self, path: &Path) -> Result<PathBuf, FileSourceError> {
        match self.place(path)? {
            Outside(source) | Held(source, _) => source.read_link(path),
            LeftOut(rel) => {
                revision_read_link(self.vcs, self.root, self.entries()?, &rel, revision_ends_in_separator(path))
            }
        }
    }
}
