use std::path::{is_separator, Path, PathBuf, MAIN_SEPARATOR, MAIN_SEPARATOR_STR};

use super::{HeldVerdict, SparseNotRead};
use ::shared::{EntryKind, FileSource, FileSourceError};

pub(super) struct LayerReader<'r> {
    pub(super) disk: &'r dyn FileSource,
    pub(super) commit: &'r dyn FileSource,
    pub(super) root: &'r Path,
    pub(super) held: &'r (dyn Fn(&str) -> HeldVerdict + Sync + 'r),
    pub(super) held_prefixes: &'r (dyn Fn(&str) -> Option<Vec<String>> + Sync + 'r),
}

impl LayerReader<'_> {
    pub(super) fn relative(&self, path: &Path) -> Option<String> {
        let rel = path.strip_prefix(self.root).ok().or_else(|| {
            path.strip_prefix(self.disk.canonicalize(self.root).ok()?).ok()
        })?;
        Some(rel.to_str()?.replace(MAIN_SEPARATOR, "/"))
    }

    pub(super) fn left_out(&self, rel: &str) -> bool {
        match (self.held)(rel) {
            HeldVerdict::NotHeld => true,
            HeldVerdict::Held => false,
            HeldVerdict::Unknown => false,
        }
    }

    pub(super) fn folder_verdict(&self, rel: &str) -> HeldVerdict {
        if rel.is_empty() { (self.held)("") } else { (self.held)(&format!("{rel}/")) }
    }

    pub(super) fn folder_left_out(&self, rel: &str) -> bool {
        self.folder_verdict(rel) == HeldVerdict::NotHeld
    }

    pub(super) fn children_read<'c>(
        &self,
        rel: &str,
        children: impl IntoIterator<Item = (&'c str, EntryKind)>,
    ) -> Result<(), SparseNotRead> {
        let unread = children.into_iter().any(|(name, kind)| {
            let child = Self::child_relative(rel, name);
            let verdict = if kind == EntryKind::Directory {
                self.folder_verdict(&child)
            } else {
                (self.held)(&child)
            };
            verdict == HeldVerdict::Unknown
        });
        if unread { Err(SparseNotRead) } else { Ok(()) }
    }

    pub(super) fn listed_folder(&self, path: &Path) -> Result<Option<String>, FileSourceError> {
        let rel = self.relative(path);
        if rel.as_deref().is_some_and(|key| self.folder_verdict(key) == HeldVerdict::Unknown) {
            return Err(SparseNotRead.into());
        }
        Ok(rel)
    }

    pub(super) fn route(&self, path: &Path) -> Result<Option<String>, FileSourceError> {
        let Some(rel) = self.relative(path) else {
            return Ok(None);
        };
        match (self.held)(&rel) {
            HeldVerdict::NotHeld => Ok(Some(rel)),
            HeldVerdict::Held => Ok(None),
            HeldVerdict::Unknown => Err(SparseNotRead.into()),
        }
    }

    pub(super) fn commit_path(&self, rel: &str, path: &Path) -> PathBuf {
        let mut commit = if rel.is_empty() { self.root.to_path_buf() } else { self.root.join(rel) };
        let ends = |path: &Path| {
            path.as_os_str().as_encoded_bytes().last().is_some_and(|&byte| is_separator(char::from(byte)))
        };
        if ends(path) && !ends(&commit) {
            commit.as_mut_os_string().push(MAIN_SEPARATOR_STR);
        }
        commit
    }

    pub(super) fn with_source<T>(
        &self,
        path: &Path,
        read: impl FnOnce(&dyn FileSource, &Path) -> Result<T, FileSourceError>,
    ) -> Result<T, FileSourceError> {
        match self.route(path)? {
            Some(rel) => read(self.commit, &self.commit_path(&rel, path)),
            None => read(self.disk, path),
        }
    }
}
