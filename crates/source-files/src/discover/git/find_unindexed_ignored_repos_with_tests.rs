// codechi:test zit
use std::fs;
use std::path::{Path, PathBuf};

use crate::discover::find_unindexed_ignored_repos_with;
use crate::discover::ScanConfig;
use ccvcslib::{ChangedPath, OwnRepository, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};

mod integration {
    use super::*;

    struct IgnoresRepos;

    impl Vcs for IgnoresRepos {
        fn shared_store(&self, dir: &Path) -> Result<PathBuf, VcsError> {
            Ok(dir.join(".git"))
        }
        fn ignored_folders(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> {
            Ok(vec!["repos/".into()])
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
        fn ignore_rule_files(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> {
            Err(VcsError::Unavailable)
        }
        fn nested_repositories(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> {
            Err(VcsError::Unavailable)
        }
        fn untracked_folders(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> {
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
    fn find_unindexed_ignored_repos_with_asks_the_vcs_it_is_given() {
        let root = std::env::temp_dir().join(format!("tessera-unindexed-with-{}", std::process::id()));
        fs::create_dir_all(root.join("repos/lib/.git")).unwrap();
        let repos = find_unindexed_ignored_repos_with(&IgnoresRepos, &crate::DiskFileSource, &root, &ScanConfig::default());
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(repos, ["repos/lib/"]);
    }
}
