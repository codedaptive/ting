//! Omitted answers fail instead of silently reporting a clean checkout.

use super::answer;
use repo_api::*;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Default)]
pub struct FakeWorkingTree {
    pub own_repository: Option<Answer<OwnRepository>>,
    pub hooks_dir: Option<Answer<PathBuf>>,
    pub dirty_paths: Option<Answer<Vec<String>>>,
    pub tracked_changes: Option<Answer<bool>>,
    pub uncommitted_paths: Option<Answer<Vec<UncommittedPath>>>,
    pub files: Option<Answer<WorkingCopyFiles>>,
    pub tracked: HashMap<String, Answer<bool>>,
    pub is_sparse: Option<Answer<bool>>,
    pub left_out_paths: Option<Answer<Vec<PathBuf>>>,
    pub ignored: HashMap<PathBuf, Answer<bool>>,
    pub ignored_folders: Option<Answer<Vec<String>>>,
    pub untracked_folders: Option<Answer<Vec<String>>>,
    pub nested_repositories: Option<Answer<Vec<String>>>,
    pub ignore_rule_files: Option<Answer<Vec<PathBuf>>>,
    pub ignore_rule_files_by_role: Option<Answer<Vec<IgnoreRuleFile>>>,
}

impl WorkingTree for FakeWorkingTree {
    fn own_repository(&self) -> Answer<OwnRepository> {
        answer(self.own_repository.as_ref())
    }

    fn hooks_dir(&self) -> Answer<PathBuf> {
        answer(self.hooks_dir.as_ref())
    }

    fn dirty_paths(&self) -> Answer<Vec<String>> {
        answer(self.dirty_paths.as_ref())
    }

    fn tracked_changes(&self) -> Answer<bool> {
        answer(self.tracked_changes.as_ref())
    }

    fn uncommitted_paths(&self) -> Answer<Vec<UncommittedPath>> {
        answer(self.uncommitted_paths.as_ref())
    }

    fn files(&self) -> Answer<WorkingCopyFiles> {
        answer(self.files.as_ref())
    }

    fn tracks_path(&self, path: &str) -> Answer<bool> {
        answer(self.tracked.get(path))
    }

    fn is_sparse(&self) -> Answer<bool> {
        answer(self.is_sparse.as_ref())
    }

    fn left_out_paths(&self) -> Answer<Vec<PathBuf>> {
        answer(self.left_out_paths.as_ref())
    }

    fn is_ignored(&self, path: &Path) -> Answer<bool> {
        answer(self.ignored.get(path))
    }

    fn ignored_folders(&self) -> Answer<Vec<String>> {
        answer(self.ignored_folders.as_ref())
    }

    fn untracked_folders(&self) -> Answer<Vec<String>> {
        answer(self.untracked_folders.as_ref())
    }

    fn nested_repositories(&self) -> Answer<Vec<String>> {
        answer(self.nested_repositories.as_ref())
    }

    fn ignore_rule_files(&self) -> Answer<Vec<PathBuf>> {
        answer(self.ignore_rule_files.as_ref())
    }

    fn ignore_rule_files_by_role(&self) -> Answer<Vec<IgnoreRuleFile>> {
        answer(self.ignore_rule_files_by_role.as_ref())
    }
}
