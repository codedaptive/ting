//! Translate working tree answers at the client boundary.

use ccvcslib::{self as git, GitVcs, Vcs, WorkTreeState};
use repo_api::*;
use shared_git::repo_error;
use std::path::{Path, PathBuf};

/// Read files and ignore rules at one working directory.
pub struct GitWorkingTree<'a> {
    pub vcs: &'a GitVcs,
    pub dir: &'a Path,
}

impl WorkingTree for GitWorkingTree<'_> {
    fn own_repository(&self) -> Answer<OwnRepository> {
        Ok(match self.vcs.own_repository(self.dir).map_err(repo_error)? {
            git::OwnRepository::None => OwnRepository::None,
            git::OwnRepository::Embedded => OwnRepository::Embedded,
            git::OwnRepository::OtherWorkingCopy => OwnRepository::OtherWorkingCopy,
        })
    }

    fn hooks_dir(&self) -> Answer<PathBuf> {
        self.vcs.hooks_dir(self.dir).map_err(repo_error)
    }

    fn dirty_paths(&self) -> Answer<Vec<String>> {
        self.vcs.dirty_paths(self.dir).map_err(repo_error)
    }

    fn tracked_changes(&self) -> Answer<bool> {
        self.vcs.tracked_changes(self.dir).map_err(repo_error)
    }

    fn uncommitted_paths(&self) -> Answer<Vec<UncommittedPath>> {
        let entries = self.vcs.uncommitted_paths(self.dir).map_err(repo_error)?;
        Ok(entries
            .into_iter()
            .map(|entry| UncommittedPath {
                path: entry.path,
                content: match entry.content {
                    git::PathContent::Id(id) => PathContent::Id(id),
                    git::PathContent::Missing => PathContent::Missing,
                    git::PathContent::Folder => PathContent::Folder,
                },
            })
            .collect())
    }

    fn files(&self) -> Answer<WorkingCopyFiles> {
        let files = self.vcs.files(self.dir).map_err(repo_error)?;
        Ok(WorkingCopyFiles {
            tracked: files.tracked,
            nested: files.nested,
            untracked: files.untracked,
        })
    }

    fn tracks_path(&self, path: &str) -> Answer<bool> {
        self.vcs.tracks_path(self.dir, path).map_err(repo_error)
    }

    fn is_sparse(&self) -> Answer<bool> {
        self.vcs.is_sparse(self.dir).map_err(repo_error)
    }

    fn left_out_paths(&self) -> Answer<Vec<PathBuf>> {
        let files = self.vcs.tracked_entries(self.dir).map_err(repo_error)?;
        Ok(files
            .into_iter()
            .filter(|f| f.state == WorkTreeState::LeftOut)
            .map(|f| f.path)
            .collect())
    }

    fn is_ignored(&self, path: &Path) -> Answer<bool> {
        self.vcs.is_ignored(self.dir, path).map_err(repo_error)
    }

    fn ignored_folders(&self) -> Answer<Vec<String>> {
        self.vcs.ignored_folders(self.dir).map_err(repo_error)
    }

    fn untracked_folders(&self) -> Answer<Vec<String>> {
        self.vcs.untracked_folders(self.dir).map_err(repo_error)
    }

    fn nested_repositories(&self) -> Answer<Vec<String>> {
        self.vcs.nested_repositories(self.dir).map_err(repo_error)
    }

    fn ignore_rule_files(&self) -> Answer<Vec<PathBuf>> {
        self.vcs.ignore_rule_files(self.dir).map_err(repo_error)
    }

    fn ignore_rule_files_by_role(&self) -> Answer<Vec<IgnoreRuleFile>> {
        let files = self.vcs.ignore_rule_files_by_role(self.dir).map_err(repo_error)?;
        Ok(files
            .into_iter()
            .map(|file| IgnoreRuleFile {
                path: file.path,
                role: match file.role {
                    git::IgnoreRole::WorkingCopyExclude => IgnoreRole::WorkingCopyExclude,
                    git::IgnoreRole::RepositoryExclude => IgnoreRole::RepositoryExclude,
                    git::IgnoreRole::ExcludesFile => IgnoreRole::ExcludesFile,
                },
            })
            .collect())
    }
}
