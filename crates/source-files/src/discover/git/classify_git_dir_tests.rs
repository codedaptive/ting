// codechi:test zit
use std::path::{Path, PathBuf};

use super::classify_git_dir::git_dir_kind_of;
use crate::discover::{classify_git_dir, GitDirKind};
use ccvcslib::{ChangedPath, OwnRepository, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};

/// A `Vcs` that knows no repository but answers every `own_repository` question `Embedded`.
struct EmbeddedEverywhere;

impl Vcs for EmbeddedEverywhere {
    fn own_repository(&self, _: &Path) -> Result<OwnRepository, VcsError> {
        Ok(OwnRepository::Embedded)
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
    fn ignored_folders(&self, _: &Path) -> Result<Vec<String>, VcsError> {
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
fn classify_git_dir_asks_the_vcs_it_is_given() {
    let absent = std::env::temp_dir().join(format!("tessera-classify-absent-{}", std::process::id()));
    assert_eq!(classify_git_dir(&EmbeddedEverywhere, &absent), GitDirKind::Embedded);
}

#[test]
fn classify_git_dir_maps_no_repository_to_none() {
    assert_eq!(git_dir_kind_of(Ok(OwnRepository::None)), GitDirKind::None);
}

#[test]
fn classify_git_dir_maps_embedded_repository_to_embedded() {
    assert_eq!(git_dir_kind_of(Ok(OwnRepository::Embedded)), GitDirKind::Embedded);
}

#[test]
fn classify_git_dir_maps_other_working_copy_to_worktree() {
    assert_eq!(git_dir_kind_of(Ok(OwnRepository::OtherWorkingCopy)), GitDirKind::Worktree);
}

#[test]
fn classify_git_dir_maps_not_a_working_copy_error_to_none() {
    assert_eq!(git_dir_kind_of(Err(VcsError::NotAWorkingCopy)), GitDirKind::None);
}

#[test]
fn classify_git_dir_maps_unavailable_error_to_none() {
    assert_eq!(git_dir_kind_of(Err(VcsError::Unavailable)), GitDirKind::None);
}

#[test]
fn classify_git_dir_maps_failed_error_to_none() {
    assert_eq!(git_dir_kind_of(Err(VcsError::Failed("failure".into()))), GitDirKind::None);
}

mod integration {
    use std::fs;

    use super::*;
    use ccvcslib::GitVcs;

    #[test]
    #[ignore = "real temp dir"]
    fn classify_git_dir_follows_the_vcs_answer_on_disk() {
        let root = std::env::temp_dir().join(format!("tessera-classify-vcs-{}", std::process::id()));
        for dir in ["clone/.git", "plain", "wt"] {
            fs::create_dir_all(root.join(dir)).unwrap();
        }
        fs::write(root.join("wt/.git"), "gitdir:\n/r/.git/worktrees/wt\n").unwrap();

        let vcs = GitVcs::default();
        let clone = classify_git_dir(&vcs, &root.join("clone"));
        let plain = classify_git_dir(&vcs, &root.join("plain"));
        let worktree = classify_git_dir(&vcs, &root.join("wt"));
        fs::remove_dir_all(&root).unwrap();

        assert_eq!(clone, GitDirKind::Embedded);
        assert_eq!(plain, GitDirKind::None);
        assert_eq!(worktree, GitDirKind::Worktree);
    }
}
