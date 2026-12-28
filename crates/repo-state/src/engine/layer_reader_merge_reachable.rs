use std::collections::HashSet;
use std::path::Path;

use super::layer_reader::LayerReader;
use super::merge_layer_children::merge_layer_children;
use ::shared::{DirEntry, EntryKind};

impl LayerReader<'_> {
    pub(super) fn merge_reachable(
        &self,
        path: &Path,
        rel: &str,
        disk: Vec<DirEntry>,
        commit: Vec<DirEntry>,
    ) -> Vec<DirEntry> {
        let committed: HashSet<&str> = commit.iter().map(|entry| entry.name.as_str()).collect();
        let reachable: Vec<DirEntry> = disk
            .iter()
            .filter(|entry| {
                entry.kind == EntryKind::Directory
                    && !committed.contains(entry.name.as_str())
                    && !self.holds_child(rel, &entry.name, entry.kind)
                    && self.has_held_descendant(
                        &path.join(&entry.name),
                        &Self::child_relative(rel, &entry.name),
                    )
            })
            .cloned()
            .collect();
        let mut merged = merge_layer_children(
            rel,
            disk,
            commit,
            |entry| (&entry.name, entry.kind),
            |child| !self.left_out(child),
        );
        merged.extend(reachable);
        merged
    }
}
