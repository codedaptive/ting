use std::path::Path;

use super::unnamed_twins::unnamed_twins;
use crate::discover::is_index_folder;
use crate::file_access::{canonical_path, followed_kind};
use ::shared::{DirEntry, EntryKind};
use super::include_walk::IncludeWalk;

impl IncludeWalk<'_> {
    pub(super) fn walk(&mut self, dir: &Path) {
        let real = canonical_path(self.files, dir).unwrap_or_else(|| dir.to_path_buf());
        if !self.visited.insert(real) {
            return;
        }
        let Ok(listing) = self.files.list_directory(dir) else {
            return;
        };
        if self.stats.is_some() && !listing.unnamed.is_empty() {
            let raw = self.files.unnamed_paths(dir).unwrap_or_default();
            for entry in unnamed_twins(self.root, dir, &listing.unnamed, &raw) {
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
}
