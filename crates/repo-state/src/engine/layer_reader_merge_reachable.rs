use std::collections::HashSet;
use std::path::Path;

use super::layer_reader::LayerReader;
use super::merge_layer_children::merge_layer_children;
use super::SparseNotRead;
use ::shared::{DirEntry, EntryKind};

impl LayerReader<'_> {
    pub(super) fn merge_reachable(
        &self,
        path: &Path,
        rel: &str,
        disk: Vec<DirEntry>,
        commit: Vec<DirEntry>,
    ) -> Result<Vec<DirEntry>, SparseNotRead> {
        let children = disk.iter().chain(&commit).map(|entry| (entry.name.as_str(), entry.kind));
        let held = self.held_child_keys(rel, children)?;
        let committed: HashSet<&str> = commit.iter().map(|entry| entry.name.as_str()).collect();
        let mut reachable = Vec::new();
        for entry in &disk {
            if entry.kind == EntryKind::Directory
                && !committed.contains(entry.name.as_str())
                && !held.contains(&Self::child_key(rel, &entry.name, entry.kind))
                && self.has_held_descendant(
                    &path.join(&entry.name),
                    &Self::child_relative(rel, &entry.name),
                )?
            {
                reachable.push(entry.clone());
            }
        }
        let mut merged = merge_layer_children(
            rel,
            disk,
            commit,
            |entry| (&entry.name, entry.kind),
            |child| held.contains(child),
        );
        merged.extend(reachable);
        Ok(merged)
    }
}
