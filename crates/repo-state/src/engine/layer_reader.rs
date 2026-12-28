use std::path::{is_separator, Path, PathBuf, MAIN_SEPARATOR, MAIN_SEPARATOR_STR};

use super::merge_layer_children::merge_layer_children;
use super::HeldVerdict;
use ::shared::{
    empty_if_missing, DirListing, FileMetadata, FileRead, FileRequest, FileSource, FileSourceError,
    UnnamedEntry,
};

pub(super) struct LayerReader<'r> {
    pub(super) disk: &'r dyn FileSource,
    pub(super) commit: &'r dyn FileSource,
    pub(super) root: &'r Path,
    pub(super) held: &'r (dyn Fn(&str) -> HeldVerdict + Sync + 'r),
}

impl LayerReader<'_> {
    fn relative(&self, path: &Path) -> Option<String> {
        let rel = path.strip_prefix(self.root).ok().or_else(|| {
            path.strip_prefix(self.disk.canonicalize(self.root).ok()?).ok()
        })?;
        Some(rel.to_str()?.replace(MAIN_SEPARATOR, "/"))
    }

    fn left_out(&self, rel: &str) -> bool {
        match (self.held)(rel) {
            HeldVerdict::NotHeld => true,
            HeldVerdict::Held => false,
            HeldVerdict::Unknown => false,
        }
    }

    fn folder_left_out(&self, rel: &str) -> bool {
        if rel.is_empty() { self.left_out("") } else { self.left_out(&format!("{rel}/")) }
    }

    fn commit_relative(&self, path: &Path) -> Option<String> {
        self.relative(path).filter(|rel| self.left_out(rel))
    }

    fn commit_path(&self, rel: &str, path: &Path) -> PathBuf {
        let mut commit = if rel.is_empty() { self.root.to_path_buf() } else { self.root.join(rel) };
        let ends = |path: &Path| {
            path.as_os_str().as_encoded_bytes().last().is_some_and(|&byte| is_separator(char::from(byte)))
        };
        if ends(path) && !ends(&commit) {
            commit.as_mut_os_string().push(MAIN_SEPARATOR_STR);
        }
        commit
    }

    fn with_source<T>(&self, path: &Path, read: impl FnOnce(&dyn FileSource, &Path) -> T) -> T {
        match self.commit_relative(path) {
            Some(rel) => read(self.commit, &self.commit_path(&rel, path)),
            None => read(self.disk, path),
        }
    }
}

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
            if let Some(rel) = self.commit_relative(&request.path) {
                commit.push(FileRequest { path: self.commit_path(&rel, &request.path), size: request.size });
                routes.push(Some(&request.path));
            } else {
                disk.push(request.clone());
                routes.push(None);
            }
        }
        let mut disk = self.disk.read_files(&disk, limit).into_iter();
        let mut commit = self.commit.read_files(&commit, limit).into_iter();
        routes
            .into_iter()
            .map(|original| {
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
        let Some(rel) = self.relative(path) else {
            return self.disk.list_directory(path);
        };
        let commit = self.commit.list_directory(&self.commit_path(&rel, path));
        let left_out = self.folder_left_out(&rel);
        let mut listing = if left_out { commit? } else { empty_if_missing(commit)? };
        if !left_out {
            let disk = self.disk.list_directory(path)?;
            let held = |child: &str| !self.left_out(child);
            listing.entries = merge_layer_children(
                &rel, disk.entries, listing.entries, |e| (&e.name, e.kind), held,
            );
            listing.unnamed = merge_layer_children(
                &rel, disk.unnamed, listing.unnamed, |u| (&u.lossy_name, u.kind), held,
            );
            listing.unnamed.sort();
        }
        listing.entries.sort();
        listing.entries.dedup();
        Ok(listing)
    }

    fn unnamed_paths(&self, path: &Path) -> Result<Vec<(UnnamedEntry, PathBuf)>, FileSourceError> {
        let Some(rel) = self.relative(path) else {
            return self.disk.unnamed_paths(path);
        };
        let folder = self.commit_path(&rel, path);
        let commit = self.commit.unnamed_paths(&folder);
        let left_out = self.folder_left_out(&rel);
        let mut entries = if left_out { commit? } else { empty_if_missing(commit)? };
        for (_, child) in &mut entries {
            if let Ok(suffix) = child.strip_prefix(&folder) {
                *child = path.join(suffix);
            }
        }
        if !left_out {
            entries = merge_layer_children(
                &rel,
                self.disk.unnamed_paths(path)?,
                entries,
                |(u, _)| (&u.lossy_name, u.kind),
                |child| !self.left_out(child),
            );
            entries.sort();
        }
        Ok(entries)
    }

    fn is_dir(&self, path: &Path) -> bool {
        self.with_source(path, |source, path| source.is_dir(path))
    }

    fn canonicalize(&self, path: &Path) -> Result<PathBuf, FileSourceError> {
        let Some(rel) = self.commit_relative(path) else {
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
