// codechi:test zut
use std::fs;
use std::path::{Path, PathBuf};

use crate::discover::list_ignored_dirs;
use ccvcslib::{ChangedPath, GitVcs, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};

/// A `Vcs` that knows no repository but lists `a/`, `b.txt` and `c/` as ignored anywhere.
struct ListsIgnoredEntries;

impl Vcs for ListsIgnoredEntries {
    fn ignored_folders(&self, _: &Path) -> Result<Vec<String>, VcsError> {
        Ok(vec!["a/".into(), "b.txt".into(), "c/".into()])
    }
    fn revision(&self, _: &Path) -> Result<Revision, VcsError> {
        Err(VcsError::Unavailable)
    }
    fn changed_between(&self, _: &Path, _: &Revision, _: &Revision) -> Result<Vec<ChangedPath>, VcsError> {
        Err(VcsError::Unavailable)
    }
    fn dirty_paths(&self, _: &Path) -> Result<Vec<String>, VcsError> {
        Err(VcsError::Unavailable)
    }
    fn files(&self, _: &Path) -> Result<WorkingCopyFiles, VcsError> {
        Err(VcsError::Unavailable)
    }
    fn is_ignored(&self, _: &Path, _: &Path) -> Result<bool, VcsError> {
        Err(VcsError::Unavailable)
    }
    fn ignore_rule_files(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> {
        Err(VcsError::Unavailable)
    }
    fn nested_repositories(&self, _: &Path) -> Result<Vec<String>, VcsError> {
        Err(VcsError::Unavailable)
    }
    fn untracked_folders(&self, _: &Path) -> Result<Vec<String>, VcsError> {
        Err(VcsError::Unavailable)
    }
    fn shared_store(&self, _: &Path) -> Result<PathBuf, VcsError> {
        Err(VcsError::Unavailable)
    }
    fn sibling_working_copies(&self, _: &Path) -> Result<Vec<SiblingWorkingCopy>, VcsError> {
        Err(VcsError::Unavailable)
    }
    fn working_copy_root(&self, _: &Path) -> Result<PathBuf, VcsError> {
        Err(VcsError::Unavailable)
    }
    fn revision_distance(&self, _: &Path, _: &Revision, _: &Revision) -> Result<u64, VcsError> {
        Err(VcsError::Unavailable)
    }
}

#[test]
fn list_ignored_dirs_asks_the_vcs_it_is_given() {
    let absent = std::env::temp_dir().join(format!("tessera-list-ignored-absent-{}", std::process::id()));
    assert_eq!(list_ignored_dirs(&ListsIgnoredEntries, &absent), ["a/", "c/"]);
}

#[cfg(test)]
mod integration {
    use super::*;

    #[test]
    fn lists_the_repos_ignored_folders_and_nothing_outside_git() {
        let root = std::env::temp_dir().join(format!("tessera-list-ignored-{}", std::process::id()));
        fs::create_dir_all(root.join("repo/repos/a")).unwrap();
        fs::write(root.join("repo/repos/a/a.ts"), "x").unwrap();
        fs::write(root.join("repo/.gitignore"), "/repos/\n").unwrap();
        shared::test_repo::git(&root.join("repo"), &["init", "-q"]);
        assert_eq!(list_ignored_dirs(&GitVcs::default(), &root.join("repo")), ["repos/"]);
        fs::remove_dir_all(&root).unwrap();
    }
}
