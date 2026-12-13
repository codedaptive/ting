use crate::model::{Tree, Model};
use crate::Answer;
use ccvcslib::{IgnoreRole, IgnoreRuleFile, WorkingCopyFiles, TrackedEntry, RevisionEntryKind, WorkTreeState};
use ccvcslib::{PathContent, UncommittedPath};
use std::collections::BTreeSet;
use std::path::Path;

pub(crate) fn content_id(text: &str) -> String {
    let mut hash = sha1_smol::Sha1::new();
    hash.update(format!("blob {}\0", text.len()).as_bytes());
    hash.update(text.as_bytes());
    hash.digest().to_string()
}

impl Tree {
    pub(crate) fn ignored_folders(&self) -> Vec<String> {
        self.ignored.iter().filter(|p| self.disk.keys().any(|f| Path::new(f).starts_with(p)))
            .map(|p| format!("{p}/")).collect()
    }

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
    pub(crate) fn pin(&mut self, dir: &Path, path: &str, id: &ccvcslib::Revision) -> Answer<()> {
        let tree = self.trees.get_mut(dir).ok_or(ccvcslib::VcsError::NotAWorkingCopy)?;
        tree.pins.insert(path.into(), id.clone());
        Ok(())
    }

    pub(crate) fn watch_paths(&self, dir: &Path) -> Answer<Vec<std::path::PathBuf>> {
        let tree = self.trees.get(dir).ok_or_else(|| ccvcslib::VcsError::Failed("no marker".into()))?;
        Ok(vec![tree.admin().join("HEAD")])
    }

    pub(crate) fn ownership(&self, dir: &Path) -> ccvcslib::OwnRepository {
        use ccvcslib::{OwnRepository, WorktreeLink};
        match self.marker(dir) {
            WorktreeLink::Absent => OwnRepository::None,
            WorktreeLink::Linked { .. } => OwnRepository::OtherWorkingCopy,
            _ => OwnRepository::Embedded,
        }
    }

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

    pub(crate) fn dirty_below(&self, dir: &Path, tracked_only: bool) -> Answer<Vec<String>> {
        let tree = self.tree(dir)?;
        let prefix = dir.strip_prefix(&tree.root).unwrap();
        Ok(self.dirty(dir, tracked_only)?.into_iter().filter_map(|p| {
            Path::new(&p).strip_prefix(prefix).ok().map(|name| name.to_string_lossy().into_owned())
        }).collect())
    }

    pub(crate) fn pending(&self, dir: &Path) -> Answer<Vec<UncommittedPath>> {
        let tree = self.tree(dir)?;
        let prefix = dir.strip_prefix(&tree.root).unwrap();
        let mut entries: Vec<_> = self.dirty(dir, false)?.into_iter()
            .filter(|p| Path::new(p).starts_with(prefix)).map(|path| {
            let content = if tree.pins.contains_key(&path) { PathContent::Folder }
                else if let Some(text) = tree.disk.get(&path) { PathContent::Id(content_id(text)) }
                else { PathContent::Missing };
            UncommittedPath { path: path.into_bytes(), content }
        }).collect();
        entries.extend(tree.raw.iter().map(|(path, text)| UncommittedPath {
            path: path.clone(), content: PathContent::Id(content_id(text)),
        }));
        entries.sort_by_cached_key(|p| String::from_utf8_lossy(&p.path).encode_utf16().collect::<Vec<_>>());
        Ok(entries)
    }
}
