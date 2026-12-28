use std::path::{is_separator, Path, PathBuf, MAIN_SEPARATOR, MAIN_SEPARATOR_STR};

use super::HeldVerdict;
use ::shared::{
    empty_if_missing, held_children, DirListing, EntryKind, FileMetadata, FileRead, FileRequest,
    FileSource, FileSourceError, UnnamedEntry,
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

    fn merge<T>(
        &self,
        rel: &str,
        disk: Vec<T>,
        commit: Vec<T>,
        name: impl Fn(&T) -> (&str, EntryKind),
    ) -> Vec<T> {
        let keyed = |items: Vec<T>| {
            items.into_iter().map(|item| {
                let (name, kind) = name(&item);
                let mut key = name.to_owned();
                if kind == EntryKind::Directory {
                    key.push('/');
                }
                (key, item)
            }).collect()
        };
        held_children(
            rel.as_bytes(),
            keyed(disk),
            keyed(commit),
            |(key, _): &(String, T)| key.as_bytes(),
            |child| !self.left_out(&String::from_utf8_lossy(child)),
        )
        .into_iter()
        .map(|(_, item)| item)
        .collect()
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
        let disk = if self.folder_left_out(&rel) { None } else { Some(self.disk.list_directory(path)?) };
        let mut listing = empty_if_missing(self.commit.list_directory(&self.commit_path(&rel, path)))?;
        if let Some(disk) = disk {
            listing.entries = self.merge(&rel, disk.entries, listing.entries, |e| (&e.name, e.kind));
            listing.unnamed = self.merge(&rel, disk.unnamed, listing.unnamed, |u| (&u.lossy_name, u.kind));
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
        let disk = if self.folder_left_out(&rel) { None } else { Some(self.disk.unnamed_paths(path)?) };
        let folder = self.commit_path(&rel, path);
        let mut entries = empty_if_missing(self.commit.unnamed_paths(&folder))?;
        for (_, child) in &mut entries {
            if let Ok(suffix) = child.strip_prefix(&folder) {
                *child = path.join(suffix);
            }
        }
        if let Some(disk) = disk {
            entries = self.merge(&rel, disk, entries, |(u, _)| (&u.lossy_name, u.kind));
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
