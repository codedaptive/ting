use crate::model::{Tree, Model};
use crate::Answer;
use ccvcslib::{IgnoreRole, IgnoreRuleFile, WorkingCopyFiles, TrackedEntry, RevisionEntryKind, WorkTreeState};
use ccvcslib::{PathContent, UncommittedPath};
use std::collections::BTreeSet;
use std::path::Path;
use std::hash::{DefaultHasher, Hash, Hasher};

pub(crate) fn content_id(text: &str) -> String {
    let mut hash = DefaultHasher::new();
    text.hash(&mut hash);
    format!("{:040x}", hash.finish())
}

impl Tree {
    pub(crate) fn ignored(&self, path: &str) -> bool {
        !self.index.contains_key(path) && self.ignored.iter().any(|p| Path::new(path).starts_with(p))
    }

    pub(crate) fn files(&self) -> WorkingCopyFiles {
        WorkingCopyFiles {
            tracked: self.index.keys().filter(|p| !self.skipped.contains(*p)).cloned().collect(),
            untracked: self.disk.keys().filter(|p| !self.index.contains_key(*p) && !self.ignored(p)).cloned().collect(),
            nested: self.pins.keys().cloned().collect(),
        }
    }

    pub(crate) fn entries(&self) -> Vec<TrackedEntry> {
        self.index.keys().map(|p| TrackedEntry {
            path: p.into(),
            kind: RevisionEntryKind::File,
            state: if self.skipped.contains(p) { WorkTreeState::LeftOut }
                else if self.disk.contains_key(p) { WorkTreeState::CheckedOut }
                else { WorkTreeState::Missing },
        }).collect()
    }

    pub(crate) fn rules(&self) -> Vec<IgnoreRuleFile> {
        let mut files = Vec::new();
        if self.admin() != self.store {
            files.push(IgnoreRuleFile { path: self.admin().join("info/exclude"), role: IgnoreRole::WorkingCopyExclude });
        }
        files.push(IgnoreRuleFile { path: self.store.join("info/exclude"), role: IgnoreRole::RepositoryExclude });
        files.push(IgnoreRuleFile { path: self.store.join("test-repo-excludes"), role: IgnoreRole::ExcludesFile });
        files
    }
}

impl Model {
    pub(crate) fn dirty(&self, dir: &Path, tracked_only: bool) -> Answer<Vec<String>> {
        let tree = self.tree(dir)?;
        let empty = Default::default();
        let before = match &tree.head {
            Some(id) => self.snapshot(dir, id)?,
            None => &empty,
        };
        let mut paths = BTreeSet::new();
        for p in before.keys().chain(tree.index.keys()).chain(tree.disk.keys()) {
            let staged = tree.index.get(p);
            if tree.ignored(p) || (tracked_only && staged.is_none() && !before.contains_key(p)) { continue; }
            if before.get(p) != staged || (!tree.skipped.contains(p) && staged != tree.disk.get(p)) {
                paths.insert(p.clone());
            }
        }
        for (p, pinned) in &tree.pins {
            if self.trees.get(&tree.root.join(p)).and_then(|t| t.head.as_ref()) != Some(pinned) {
                paths.insert(p.clone());
            }
        }
        Ok(paths.into_iter().collect())
    }

    pub(crate) fn pending(&self, dir: &Path) -> Answer<Vec<UncommittedPath>> {
        let tree = self.tree(dir)?;
        Ok(self.dirty(dir, false)?.into_iter().map(|path| {
            let content = if tree.pins.contains_key(&path) { PathContent::Folder }
                else if let Some(text) = tree.disk.get(&path) { PathContent::Id(content_id(text)) }
                else { PathContent::Missing };
            UncommittedPath { path: path.into_bytes(), content }
        }).collect())
    }
}
