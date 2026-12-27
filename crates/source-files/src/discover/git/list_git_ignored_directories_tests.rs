// codechi:test zut
use std::fs;
use std::path::{Path, PathBuf};

use crate::discover::list_git_ignored_directories;
use ccvcslib::{ChangedPath, GitVcs, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};

/// A `Vcs` that knows no repository but lists `x` and `y/` as ignored anywhere.
struct ListsIgnoredEntries;

impl Vcs for ListsIgnoredEntries {
    fn ignored_folders(&self, _: &Path) -> Result<Vec<String>, VcsError> {
        Ok(vec!["x".into(), "y/".into()])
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
fn list_git_ignored_directories_asks_the_vcs_it_is_given() {
    let absent = std::env::temp_dir().join(format!("tessera-ignored-dirs-absent-{}", std::process::id()));
    assert_eq!(list_git_ignored_directories(&ListsIgnoredEntries, &absent), ["x/", "y/"]);
}

#[cfg(test)]
mod integration {
    use super::*;

    #[test]
    fn lists_ignored_folders_relative_to_a_subfolder_root_without_the_self_entry() {
        let root = std::env::temp_dir().join(format!("tessera-ignored-dirs-{}", std::process::id()));
        fs::create_dir_all(root.join("app/pkg/build")).unwrap();
        fs::create_dir_all(root.join("child/src")).unwrap();
        fs::write(root.join("app/pkg/build/out.ts"), "x").unwrap();
        fs::write(root.join("app/pkg/app.ts"), "x").unwrap();
        fs::write(root.join("child/src/a.ts"), "x").unwrap();
        fs::write(root.join(".gitignore"), "build/\n/child/\n").unwrap();
        shared::test_repo::git(&root, &["init", "-q"]);
        assert_eq!(list_git_ignored_directories(&GitVcs::default(), &root.join("app")), ["pkg/build/"]);
        assert!(list_git_ignored_directories(&GitVcs::default(), &root.join("child")).is_empty());
        fs::remove_dir_all(&root).unwrap();
    }
}
