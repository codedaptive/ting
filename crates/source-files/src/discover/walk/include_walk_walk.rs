use std::path::Path;

use super::include_reaches_below::include_reaches_below;
use super::read_unnamed_twins::read_unnamed_twins;
use crate::discover::{is_index_folder, relative_path};
use crate::file_access::{canonical_path, followed_kind};
use ::shared::{DirEntry, EntryKind, FileSourceError};
use super::include_walk::IncludeWalk;

impl IncludeWalk<'_> {
    pub(super) fn walk(&mut self, dir: &Path) {
        let real = canonical_path(self.files, dir).unwrap_or_else(|| dir.to_path_buf());
        if !self.visited.insert(real) {
            return;
        }
        let listing = match self.files.list_directory(dir) {
            Ok(listing) => listing,
            Err(FileSourceError::Io(_)) => return self.count_unreadable(dir),
            Err(_) => return,
        };
        if self.stats.is_some() && !listing.unnamed.is_empty() {
            for entry in read_unnamed_twins(self.files, self.root, dir, &listing.unnamed) {
                self.visit(&entry.path, entry.kind == EntryKind::Directory, Some(&entry));
            }
        }
        for DirEntry { name, kind } in listing.entries {
            if name == ".git" || is_index_folder(&name, &self.config.index_folder) {
                continue;
            }
            let abs = dir.join(&name);
            if let Some(kind) = followed_kind(self.files, &abs, kind) {
                self.visit(&abs, kind == EntryKind::Directory, None);
            }
        }
    }

    fn count_unreadable(&mut self, dir: &Path) {
        let (Some(stats), Some(rel)) = (self.stats.as_deref_mut(), relative_path(self.root, dir)) else {
            return;
        };
        let rel = format!("{rel}/");
        if self.scope.ignores_folder(&rel, &(rel.clone(), usize::MAX))
            && include_reaches_below(&self.config.include, &rel)
            && self.held.insert(rel)
        {
            stats.not_indexed_unnamed += 1;
        }
    }
}
