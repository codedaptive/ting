use crate::{Answer, Repository, files::content_id, history::diff};
use ccvcslib::{Vcs, VcsError, Changes, ChangesSince, ChangedPath, Revision, RevisionEntry, RevisionEntryKind};
use ccvcslib::{WorktreeLink, WorkingCopyFiles, SiblingWorkingCopy, HooksFolder, OwnRepository};
use ccvcslib::{UncommittedPath, IgnoreRuleFile, TrackedEntry};
use std::path::{Path, PathBuf};

impl Vcs for Repository {
    fn make_repository(&self, dir: &Path) -> Answer<()> {
        self.model.borrow_mut().init(dir);
        Ok(())
    }
    fn stage_all(&self, dir: &Path) -> Answer<()> {
        self.model.borrow_mut().stage(dir)
    }
    fn commit_index(&self, dir: &Path, _: &str, _: &str, _: &str) -> Answer<Revision> {
        self.model.borrow_mut().commit(dir)
    }
    fn record_nested_repository(&self, dir: &Path, path: &str, id: &Revision) -> Answer<()> {
        let mut model = self.model.borrow_mut();
        let tree = model.trees.get_mut(dir).ok_or(VcsError::NotAWorkingCopy)?;
        tree.pins.insert(path.into(), id.clone());
        Ok(())
    }
    fn revision(&self, dir: &Path) -> Answer<Revision> {
        self.record("revision", dir);
        self.revision.clone().unwrap_or_else(|| self.model.borrow().head(dir))
    }
    fn resolve_revision(&self, dir: &Path, name: &str) -> Answer<Option<Revision>> {
        self.resolution.clone().unwrap_or_else(|| self.model.borrow().resolve(dir, name))
    }
    fn revision_distance(&self, dir: &Path, a: &Revision, b: &Revision) -> Answer<u64> {
        self.model.borrow().distance(dir, a, b)
    }
    fn common_ancestor(&self, dir: &Path, name: &str) -> Answer<Option<Revision>> {
        self.ancestor.clone().unwrap_or_else(|| self.model.borrow().ancestor(dir, name))
    }
    fn changed_between(&self, dir: &Path, a: &Revision, b: &Revision) -> Answer<Vec<ChangedPath>> {
        self.record("changed_between", dir);
        if let Some(read) = &self.changed_between { return read(dir, a, b); }
        let m = self.model.borrow();
        Ok(diff(m.snapshot(dir, a)?, m.snapshot(dir, b)?))
    }
    fn changes(&self, dir: &Path, since: &ChangesSince) -> Answer<Option<Changes>> {
        self.asked.borrow_mut().push(since.clone());
        self.answers.borrow_mut().pop_front().or_else(|| self.changes.clone())
            .unwrap_or_else(|| self.model.borrow().changes(dir, since))
    }
    fn file_at_revision(&self, dir: &Path, id: &Revision, path: &str) -> Answer<Option<String>> {
        self.file_reads.borrow_mut().push((dir.into(), id.0.clone(), path.into()));
        if let Some(text) = &self.text { return text.clone(); }
        Ok(self.model.borrow().snapshot(dir, id)?.get(path).cloned())
    }
    fn files_at_revision(&self, dir: &Path, id: &Revision) -> Answer<Vec<RevisionEntry>> {
        Ok(self.model.borrow().snapshot(dir, id)?.iter().map(|(p, s)|
            RevisionEntry::new(RevisionEntryKind::File, content_id(s), p)).collect())
    }
    fn dirty_paths(&self, dir: &Path) -> Answer<Vec<String>> {
        self.record("dirty_paths", dir);
        self.dirty_paths.clone().unwrap_or_else(|| self.model.borrow().dirty(dir, false))
    }
    fn tracked_changes(&self, dir: &Path) -> Answer<bool> {
        self.tracked.clone().unwrap_or_else(|| Ok(!self.model.borrow().dirty(dir, true)?.is_empty()))
    }
    fn uncommitted_paths(&self, dir: &Path) -> Answer<Vec<UncommittedPath>> {
        self.record("uncommitted_paths", dir);
        self.uncommitted.clone().unwrap_or_else(|| self.model.borrow().pending(dir))
    }
    fn files(&self, dir: &Path) -> Answer<WorkingCopyFiles> {
        Ok(self.model.borrow().tree(dir)?.files())
    }
    fn tracks_path(&self, dir: &Path, path: &str) -> Answer<bool> {
        Ok(self.model.borrow().tree(dir)?.index.contains_key(path))
    }
    fn tracked_entries(&self, dir: &Path) -> Answer<Vec<TrackedEntry>> {
        Ok(self.model.borrow().tree(dir)?.entries())
    }
    fn is_sparse(&self, dir: &Path) -> Answer<bool> {
        Ok(!self.model.borrow().tree(dir)?.skipped.is_empty())
    }
    fn is_ignored(&self, dir: &Path, path: &Path) -> Answer<bool> {
        let model = self.model.borrow();
        let tree = model.tree(dir)?;
        Ok(tree.ignored(&path.strip_prefix(&tree.root).unwrap_or(path).to_string_lossy()))
    }
    fn ignored_folders(&self, dir: &Path) -> Answer<Vec<String>> {
        let m = self.model.borrow();
        let tree = m.tree(dir)?;
        Ok(tree.ignored.iter().filter(|p| tree.disk.keys().any(|f| Path::new(f).starts_with(p)))
            .map(|p| format!("{p}/")).collect())
    }
    fn ignore_rule_files(&self, dir: &Path) -> Answer<Vec<PathBuf>> {
        Ok(self.model.borrow().tree(dir)?.rules().into_iter().map(|r| r.path).collect())
    }
    fn ignore_rule_files_by_role(&self, dir: &Path) -> Answer<Vec<IgnoreRuleFile>> {
        Ok(self.model.borrow().tree(dir)?.rules())
    }
    fn nested_repositories(&self, dir: &Path) -> Answer<Vec<String>> {
        Ok(self.model.borrow().tree(dir)?.files().nested)
    }
    fn untracked_folders(&self, dir: &Path) -> Answer<Vec<String>> {
        Ok(self.model.borrow().tree(dir)?.files().untracked)
    }
    fn shared_store(&self, dir: &Path) -> Answer<PathBuf> {
        if let Some(read) = &self.shared_store { return read(dir); }
        Ok(self.model.borrow().tree(dir)?.store.clone())
    }
    fn working_copy_root(&self, dir: &Path) -> Answer<PathBuf> {
        self.record("working_copy_root", dir);
        if let Some(read) = &self.working_copy_root { return read(dir); }
        Ok(self.model.borrow().tree(dir)?.root.clone())
    }
    fn sibling_working_copies(&self, dir: &Path) -> Answer<Vec<SiblingWorkingCopy>> {
        if let Some(read) = &self.sibling_working_copies { return read(dir); }
        self.model.borrow().siblings(dir)
    }
    fn own_repository(&self, dir: &Path) -> Answer<OwnRepository> {
        Ok(match self.model.borrow().marker(dir) {
            WorktreeLink::Absent => OwnRepository::None,
            WorktreeLink::Linked { .. } => OwnRepository::OtherWorkingCopy,
            _ => OwnRepository::Embedded,
        })
    }
    fn worktree_link(&self, dir: &Path) -> Answer<WorktreeLink> {
        self.marker.clone().unwrap_or_else(|| Ok(self.model.borrow().marker(dir)))
    }
    fn head_watch_paths(&self, dir: &Path) -> Answer<Vec<PathBuf>> {
        let m = self.model.borrow();
        let tree = m.trees.get(dir).ok_or_else(|| VcsError::Failed("no marker".into()))?;
        Ok(vec![tree.admin().join("HEAD")])
    }
    fn hooks_folder(&self, dir: &Path) -> Answer<HooksFolder> {
        Ok(HooksFolder { folder: self.model.borrow().tree(dir)?.store.join("hooks"), configured: None })
    }
}
