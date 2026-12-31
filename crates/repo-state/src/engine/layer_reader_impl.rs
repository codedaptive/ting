use std::path::{Path, PathBuf};

use super::layer_reader::LayerReader;
use super::merge_layer_children::merge_layer_children;
use super::HeldVerdict;
use ::shared::{
    DirListing, DirState, FileMetadata, FileRead, FileRequest, FileSource, FileSourceError,
    UnnamedEntry,
};

impl FileSource for LayerReader<'_> {
    fn read_files(
        &self,
        requests: &[FileRequest],
        limit: u64,
    ) -> Vec<Result<FileRead, FileSourceError>> {
        let mut disk = Vec::new();
        let mut commit = Vec::new();
        let mut routes = Vec::with_capacity(requests.len());
        for request in requests {
            match self.route(&request.path) {
                Ok(Some(rel)) => {
                    commit.push(FileRequest {
                        path: self.commit_path(&rel, &request.path),
                        size: request.size,
                    });
                    routes.push(Ok(Some(&request.path)));
                }
                Ok(None) => {
                    disk.push(request.clone());
                    routes.push(Ok(None));
                }
                Err(error) => routes.push(Err(error)),
            }
        }
        let read = |source: &dyn FileSource, batch: &[FileRequest]| {
            if batch.is_empty() { Vec::new() } else { source.read_files(batch, limit) }
        };
        let mut disk = read(self.disk, &disk).into_iter();
        let mut commit = read(self.commit, &commit).into_iter();
        routes
            .into_iter()
            .map(|route| {
                let original = route?;
                let results = if original.is_some() { &mut commit } else { &mut disk };
                let mut read = results.next().ok_or_else(|| {
                    FileSourceError::Io("read_files returned too few results".into())
                })??;
                if let Some(path) = original {
                    read.path.clone_from(path);
                }
                Ok(read)
            })
            .collect()
    }

    fn list_directory(&self, path: &Path) -> Result<DirListing, FileSourceError> {
        let Some(rel) = self.listed_folder(path)? else {
            return self.disk.list_directory(path);
        };
        let (mut listing, disk) = self.read_layers(
            path,
            &rel,
            self.commit.list_directory(&self.commit_path(&rel, path)),
            || self.disk.list_directory(path),
            |disk| {
                let children = disk
                    .entries
                    .iter()
                    .map(|e| (e.name.as_str(), e.kind))
                    .chain(disk.unnamed.iter().map(|u| (u.lossy_name.as_str(), u.kind)));
                Ok(!self.held_child_keys(&rel, children)?.is_empty())
            },
        )?;
        let unnamed = disk.unnamed.iter().chain(&listing.unnamed);
        let held = self.held_child_keys(&rel, unnamed.map(|u| (u.lossy_name.as_str(), u.kind)))?;
        listing.entries = self.merge_reachable(path, &rel, disk.entries, listing.entries)?;
        listing.unnamed = merge_layer_children(
            &rel,
            disk.unnamed,
            listing.unnamed,
            |u| (&u.lossy_name, u.kind),
            |child| held.contains(child),
        );
        listing.unnamed.sort();
        listing.entries.sort();
        listing.entries.dedup();
        Ok(listing)
    }

    fn unnamed_paths(&self, path: &Path) -> Result<Vec<(UnnamedEntry, PathBuf)>, FileSourceError> {
        let Some(rel) = self.listed_folder(path)? else {
            return self.disk.unnamed_paths(path);
        };
        let folder = self.commit_path(&rel, path);
        let (mut entries, disk) = self.read_layers(
            path,
            &rel,
            self.commit.unnamed_paths(&folder),
            || self.disk.unnamed_paths(path),
            |disk| {
                let unnamed = disk.iter().map(|(u, _)| (u.lossy_name.as_str(), u.kind));
                if !self.held_child_keys(&rel, unnamed)?.is_empty() {
                    return Ok(true);
                }
                self.disk.list_directory(path).map_or(Ok(false), |listing| {
                    let named = listing.entries.iter().map(|e| (e.name.as_str(), e.kind));
                    Ok(!self.held_child_keys(&rel, named)?.is_empty())
                })
            },
        )?;
        let children = disk.iter().chain(&entries).map(|(u, _)| (u.lossy_name.as_str(), u.kind));
        let held = self.held_child_keys(&rel, children)?;
        for (_, child) in &mut entries {
            if let Ok(suffix) = child.strip_prefix(&folder) {
                *child = path.join(suffix);
            }
        }
        entries = merge_layer_children(
            &rel,
            disk,
            entries,
            |(u, _)| (&u.lossy_name, u.kind),
            |child| held.contains(child),
        );
        entries.sort();
        Ok(entries)
    }

    fn is_dir(&self, path: &Path) -> bool {
        self.with_source(path, |source, path| Ok(source.is_dir(path))).unwrap_or(false)
    }

    fn dir_state(&self, path: &Path) -> DirState {
        let Some(rel) = self.relative(path) else {
            return self.disk.dir_state(path);
        };
        match self.folder_verdict(&rel) {
            HeldVerdict::Unknown => DirState::NotRead,
            HeldVerdict::Held => self.disk.dir_state(path),
            HeldVerdict::NotHeld => self.commit.dir_state(&self.commit_path(&rel, path)),
        }
    }

    fn canonicalize(&self, path: &Path) -> Result<PathBuf, FileSourceError> {
        let Some(rel) = self.route(path)? else {
            return self.disk.canonicalize(path);
        };
        self.commit.canonicalize(&self.commit_path(&rel, path))?;
        Ok(self.disk.canonicalize(self.root)?.join(rel))
    }

    fn metadata(&self, path: &Path) -> Result<FileMetadata, FileSourceError> {
        self.with_source(path, |source, path| source.metadata(path))
    }

    fn symlink_metadata(&self, path: &Path) -> Result<FileMetadata, FileSourceError> {
        self.with_source(path, |source, path| source.symlink_metadata(path))
    }

    fn read_link(&self, path: &Path) -> Result<PathBuf, FileSourceError> {
        self.with_source(path, |source, path| source.read_link(path))
    }
}
