use std::collections::{BTreeSet, HashSet};
use std::path::{Path, PathBuf};

use crate::file_access::{canonical_path, followed_kind};
use ::shared::{DirEntry, EntryKind, FileSource, FileSourceError};
use super::include_reaches_below::include_reaches_below;
use super::unnamed_twins::unnamed_twins;
use crate::discover::{is_index_folder, ScanConfig, ScanSkipStats};

pub(in crate::discover) fn count_unheld_ignored(
    files: &dyn FileSource,
    root: &Path,
    pruned: &BTreeSet<String>,
    held: &HashSet<String>,
    config: &ScanConfig,
    unnamed_held: &mut HashSet<(String, usize)>,
    stats: &mut ScanSkipStats,
) {
    if pruned.is_empty() {
        return;
    }
    let leading = held
        .iter()
        .map(|path| path.trim_end_matches('/'))
        .chain(unnamed_held.iter().map(|(parent, _)| parent.as_str()))
        .flat_map(|path| path.match_indices('/').map(move |(at, _)| &path[..=at]))
        .collect();
    let mut count = Count { files, root, held, leading, config, unnamed_held, visited: HashSet::new(), stats };
    for rel in pruned {
        count.entry(rel);
    }
}

struct Count<'a> {
    files: &'a dyn FileSource,
    root: &'a Path,
    held: &'a HashSet<String>,
    leading: HashSet<&'a str>,
    config: &'a ScanConfig,
    visited: HashSet<PathBuf>,
    unnamed_held: &'a HashSet<(String, usize)>,
    stats: &'a mut ScanSkipStats,
}

impl Count<'_> {
    fn entry(&mut self, rel: &str) {
        if !self.leading.contains(rel) {
            if !self.held.contains(rel) {
                self.stats.ignored_paths += 1;
                self.stats.ignored_data += 1;
            }
            return;
        }
        let dir = self.root.join(rel);
        let real = canonical_path(self.files, &dir).unwrap_or_else(|| dir.to_path_buf());
        if !self.visited.insert(real) {
            return;
        }
        let listing = match self.files.list_directory(&dir) {
            Ok(listing) => listing,
            Err(FileSourceError::Io(_)) if !self.held.contains(rel) => return self.unreadable(rel),
            Err(_) => return,
        };
        for entry in unnamed_twins(self.root, &dir, &listing.unnamed, &[]) {
            if !self.unnamed_held.contains(&entry.key) {
                self.stats.ignored_paths += 1;
                self.stats.ignored_data += 1;
            }
        }
        for DirEntry { name, kind } in listing.entries {
            if name == ".git" || is_index_folder(&name, &self.config.index_folder) {
                continue;
            }
            let Some(kind) = followed_kind(self.files, &dir.join(&name), kind) else {
                continue;
            };
            let slash = if kind == EntryKind::Directory { "/" } else { "" };
            self.entry(&format!("{rel}{name}{slash}"));
        }
    }

    fn unreadable(&mut self, rel: &str) {
        if include_reaches_below(&self.config.include, rel) {
            self.stats.not_indexed_unnamed += 1;
        } else {
            self.stats.ignored_paths += 1;
            self.stats.ignored_data += 1;
        }
    }
}
