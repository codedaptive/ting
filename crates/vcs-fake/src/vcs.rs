use crate::{Answer, Repository, files::content_id, history::diff};
use ccvcslib::{Vcs, Changes, ChangesSince, ChangedPath, Revision, RevisionEntry, RevisionEntryKind};
use ccvcslib::{WorktreeLink, WorkingCopyFiles, SiblingWorkingCopy, HooksFolder, OwnRepository};
use ccvcslib::{UncommittedPath, IgnoreRuleFile, TrackedEntry};
use std::path::{Path, PathBuf};

impl Vcs for Repository {
    fn make_repository(&self, dir: &Path) -> Answer<()> {
        self.record("make_repository", dir)?;
        self.model.borrow_mut().init(dir);
        Ok(())
    }
    fn stage_all(&self, dir: &Path) -> Answer<()> {
        self.record("stage_all", dir)?;
        self.model.borrow_mut().stage(dir)
    }
    fn commit_index(&self, dir: &Path, _: &str, _: &str, _: &str) -> Answer<Revision> {
        self.record("commit_index", dir)?;
        self.model.borrow_mut().commit(dir)
    }
    fn record_nested_repository(&self, dir: &Path, path: &str, id: &Revision) -> Answer<()> {
        self.record("record_nested_repository", dir)?;
        self.model.borrow_mut().pin(dir, path, id)
    }
    fn revision(&self, dir: &Path) -> Answer<Revision> {
        self.record("revision", dir)?;
        self.model.borrow().head(dir)
    }
    fn resolve_revision(&self, dir: &Path, name: &str) -> Answer<Option<Revision>> {
        self.record("resolve_revision", dir)?;
        self.model.borrow().resolve(dir, name)
    }
    fn revision_distance(&self, dir: &Path, a: &Revision, b: &Revision) -> Answer<u64> {
        self.record("revision_distance", dir)?;
        self.model.borrow().distance(dir, a, b)
    }
    fn common_ancestor(&self, dir: &Path, name: &str) -> Answer<Option<Revision>> {
        self.record("common_ancestor", dir)?;
        self.model.borrow().ancestor(dir, name)
    }
    fn changed_between(&self, dir: &Path, a: &Revision, b: &Revision) -> Answer<Vec<ChangedPath>> {
        self.record("changed_between", dir)?;
        self.comparisons.borrow_mut().push((dir.into(), a.clone(), b.clone()));
        let m = self.model.borrow();
        Ok(diff(m.snapshot(dir, a)?, m.snapshot(dir, b)?))
    }
    fn changes(&self, dir: &Path, since: &ChangesSince) -> Answer<Option<Changes>> {
        self.asked.borrow_mut().push(since.clone());
        self.record("changes", dir)?;
        self.read_changes(dir, since)
    }
    fn file_at_revision(&self, dir: &Path, id: &Revision, path: &str) -> Answer<Option<String>> {
        self.file_reads.borrow_mut().push((dir.into(), id.0.clone(), path.into()));
        self.record("file_at_revision", dir)?;
        let model = self.model.borrow();
        let folder = dir.strip_prefix(&model.tree(dir)?.root).unwrap();
        let name = folder.join(path).to_string_lossy().replace(std::path::MAIN_SEPARATOR, "/");
        Ok(model.snapshot(dir, id)?.get(&name).cloned())
    }
    fn files_at_revision(&self, dir: &Path, id: &Revision) -> Answer<Vec<RevisionEntry>> {
        self.record("files_at_revision", dir)?;
        Ok(self.model.borrow().snapshot(dir, id)?.iter().map(|(p, s)|
            RevisionEntry::new(RevisionEntryKind::File, content_id(s), p)).collect())
    }
    fn dirty_paths(&self, dir: &Path) -> Answer<Vec<String>> {
        self.record("dirty_paths", dir)?;
        self.model.borrow().dirty_below(dir, false)
    }
    fn tracked_changes(&self, dir: &Path) -> Answer<bool> {
        self.record("tracked_changes", dir)?;
        Ok(!self.model.borrow().dirty_below(dir, true)?.is_empty())
    }
    fn uncommitted_paths(&self, dir: &Path) -> Answer<Vec<UncommittedPath>> {
        self.record("uncommitted_paths", dir)?;
        self.model.borrow().pending(dir)
    }
    fn files(&self, dir: &Path) -> Answer<WorkingCopyFiles> {
        self.record("files", dir)?;
        Ok(self.model.borrow().tree(dir)?.files())
    }
    fn tracks_path(&self, dir: &Path, path: &str) -> Answer<bool> {
        self.record("tracks_path", dir)?;
        Ok(self.model.borrow().tree(dir)?.index.contains_key(path))
    }
    fn tracked_entries(&self, dir: &Path) -> Answer<Vec<TrackedEntry>> {
        self.record("tracked_entries", dir)?;
        Ok(self.model.borrow().tree(dir)?.entries())
    }
    fn is_sparse(&self, dir: &Path) -> Answer<bool> {
        self.record("is_sparse", dir)?;
        Ok(!self.model.borrow().tree(dir)?.skipped.is_empty())
    }
    fn is_ignored(&self, dir: &Path, path: &Path) -> Answer<bool> {
        self.record("is_ignored", dir)?;
        let model = self.model.borrow();
        let tree = model.tree(dir)?;
        Ok(tree.ignored(&path.strip_prefix(&tree.root).unwrap_or(path).to_string_lossy()))
    }
    fn ignored_folders(&self, dir: &Path) -> Answer<Vec<String>> {
        self.record("ignored_folders", dir)?;
        Ok(self.model.borrow().tree(dir)?.ignored_folders())
    }
    fn ignore_rule_files(&self, dir: &Path) -> Answer<Vec<PathBuf>> {
        self.record("ignore_rule_files", dir)?;
        Ok(self.model.borrow().tree(dir)?.rules().into_iter().map(|r| r.path).collect())
    }
    fn ignore_rule_files_by_role(&self, dir: &Path) -> Answer<Vec<IgnoreRuleFile>> {
        self.record("ignore_rule_files_by_role", dir)?;
        Ok(self.model.borrow().tree(dir)?.rules())
    }
    fn nested_repositories(&self, dir: &Path) -> Answer<Vec<String>> {
        self.record("nested_repositories", dir)?;
        Ok(self.model.borrow().tree(dir)?.files().nested)
    }
    fn untracked_folders(&self, dir: &Path) -> Answer<Vec<String>> {
        self.record("untracked_folders", dir)?;
        Ok(self.model.borrow().tree(dir)?.files().untracked)
    }
    fn shared_store(&self, dir: &Path) -> Answer<PathBuf> {
        self.record("shared_store", dir)?;
        Ok(self.model.borrow().tree(dir)?.store.clone())
    }
    fn working_copy_root(&self, dir: &Path) -> Answer<PathBuf> {
        self.record("working_copy_root", dir)?;
        Ok(self.model.borrow().tree(dir)?.root.clone())
    }
    fn sibling_working_copies(&self, dir: &Path) -> Answer<Vec<SiblingWorkingCopy>> {
        self.record("sibling_working_copies", dir)?;
        self.model.borrow().siblings(dir)
    }
    fn own_repository(&self, dir: &Path) -> Answer<OwnRepository> {
        self.record("own_repository", dir)?;
        Ok(self.model.borrow().ownership(dir))
    }
    fn worktree_link(&self, dir: &Path) -> Answer<WorktreeLink> {
        self.record("worktree_link", dir)?;
        Ok(self.model.borrow().marker(dir))
    }
    fn head_watch_paths(&self, dir: &Path) -> Answer<Vec<PathBuf>> {
        self.record("head_watch_paths", dir)?;
        self.model.borrow().watch_paths(dir)
    }
    fn hooks_folder(&self, dir: &Path) -> Answer<HooksFolder> {
        self.record("hooks_folder", dir)?;
        Ok(HooksFolder { folder: self.model.borrow().tree(dir)?.store.join("hooks"), configured: None })
    }
}
