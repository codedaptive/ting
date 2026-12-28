use std::path::{is_separator, Path, PathBuf, MAIN_SEPARATOR, MAIN_SEPARATOR_STR};

use super::HeldVerdict;
use ::shared::FileSource;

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

    pub(super) fn folder_left_out(&self, rel: &str) -> bool {
        if rel.is_empty() { self.left_out("") } else { self.left_out(&format!("{rel}/")) }
    }

    pub(super) fn commit_relative(&self, path: &Path) -> Option<String> {
        self.relative(path).filter(|rel| self.left_out(rel))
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

    pub(super) fn with_source<T>(&self, path: &Path, read: impl FnOnce(&dyn FileSource, &Path) -> T) -> T {
        match self.commit_relative(path) {
            Some(rel) => read(self.commit, &self.commit_path(&rel, path)),
            None => read(self.disk, path),
        }
    }
}
