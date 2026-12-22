// codechi:test zit
use std::fs;
use std::path::{Path, PathBuf};

use crate::discover::discover_embedded_repo_roots_with;
use crate::discover::ScanConfig;
use ccvcslib::{ChangedPath, OwnRepository, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};

/// A `Vcs` that lists `sub/` as untracked in every folder, takes a folder with a `.git` entry for a repository of its
/// own, and has a shared store only when `store` is set.
struct ListsUntrackedSub {
    store: bool,
}

impl Vcs for ListsUntrackedSub {
    fn shared_store(&self, dir: &Path) -> Result<PathBuf, VcsError> {
        if self.store { Ok(dir.join(".git")) } else { Err(VcsError::Unavailable) }
    }
    fn untracked_folders(&self, _: &Path) -> Result<Vec<String>, VcsError> {
        Ok(vec!["sub/".into()])
    }
    fn own_repository(&self, dir: &Path) -> Result<OwnRepository, VcsError> {
        Ok(if dir.join(".git").exists() { OwnRepository::Embedded } else { OwnRepository::None })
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

mod integration {
    use super::*;

    #[test]
    #[ignore = "real temp dir"]
    fn discover_embedded_repo_roots_with_asks_the_vcs_it_is_given() {
        let root = std::env::temp_dir().join(format!("tessera-embedded-with-{}", std::process::id()));
        fs::create_dir_all(root.join("sub/.git")).unwrap();
        let rows: [(bool, &[&str]); 2] = [(true, &["sub/"]), (false, &[])];
        for (store, expected) in rows {
            let roots = discover_embedded_repo_roots_with(&ListsUntrackedSub { store }, &crate::DiskFileSource, &root, &ScanConfig::default());
            assert_eq!(roots, expected, "store {store}");
        }
        fs::remove_dir_all(&root).unwrap();
    }
}
