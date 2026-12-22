// codechi:test rit
use std::fs;
use std::path::{Path, PathBuf};

use crate::discover::git_visible_files;
use crate::discover::ScanConfig;
use ccvcslib::{ChangedPath, GitVcs, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};

#[test]
#[ignore = "real temp dir"]
fn applies_the_defaults_to_tracked_files_and_steps_aside_for_an_ignored_root() {
    let root = std::env::temp_dir().join(format!("tessera-visible-{}", std::process::id()));
    for rel in ["app.ts", "dist/out.ts", "child/src/a.ts"] {
        fs::create_dir_all(root.join(rel).parent().unwrap()).unwrap();
        fs::write(root.join(rel), "x").unwrap();
    }
    fs::write(root.join(".gitignore"), "/child/\n").unwrap();
    shared::test_repo::git(&root, &["init", "-q"]);
    shared::test_repo::git(&root, &["add", "-f", "app.ts", "dist/out.ts"]);
    let mut files = git_visible_files(&GitVcs::default(), &crate::DiskFileSource, &root, &ScanConfig::default(), None).unwrap();
    files.sort();
    assert_eq!(files, [".gitignore", "app.ts"]);
    assert!(git_visible_files(&GitVcs::default(), &crate::DiskFileSource, &root.join("child"), &ScanConfig::default(), None).is_none());
    fs::remove_dir_all(&root).unwrap();
}

/// A `Vcs` that takes its folder for a working copy root tracking one file, `a.ts`.
struct TracksOneFile(PathBuf);

impl Vcs for TracksOneFile {
    fn working_copy_root(&self, _: &Path) -> Result<PathBuf, VcsError> {
        Ok(self.0.clone())
    }
    fn files(&self, _: &Path) -> Result<WorkingCopyFiles, VcsError> {
        Ok(WorkingCopyFiles { tracked: vec!["a.ts".into()], ..WorkingCopyFiles::default() })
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
    fn revision_distance(&self, _: &Path, _: &Revision, _: &Revision) -> Result<u64, VcsError> {
        Err(VcsError::Unavailable)
    }
}

mod integration {
    use super::*;

    #[test]
    #[ignore = "real temp dir"]
    fn git_visible_files_counts_every_ignored_path_as_data() {
        let tree = shared::test_repo::TempDir::new("git-ignored-data");
        for rel in ["node_modules/x.js", "gen/a.rs", "gen/b.rs", "secret.rs", "src/main.rs"] {
            fs::create_dir_all(tree.path.join(rel).parent().unwrap()).unwrap();
            fs::write(tree.path.join(rel), "x").unwrap();
        }
        fs::write(tree.path.join(".gitignore"), "gen/\nsecret.rs\n").unwrap();
        shared::test_repo::git(&tree.path, &["init", "-q"]);
        let mut stats = crate::discover::ScanSkipStats::default();
        git_visible_files(&GitVcs::default(), &crate::DiskFileSource, &tree.path, &ScanConfig::default(), Some(&mut stats)).unwrap();
        assert_eq!((stats.ignored_paths, stats.ignored_data), (3, 3));
    }

    #[test]
    #[ignore = "real temp dir"]
    fn git_visible_files_asks_the_vcs_it_is_given() {
        let root = std::env::temp_dir().join(format!("tessera-visible-fake-{}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        let files = git_visible_files(&TracksOneFile(root.clone()), &crate::DiskFileSource, &root, &ScanConfig::default(), None);
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(files, Some(vec!["a.ts".to_string()]));
    }
}
