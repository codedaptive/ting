// codechi:test rit
use std::fs;
use std::path::{Path, PathBuf};

use crate::discover::scan_directory_walk;
use crate::discover::ScanConfig;
use ccvcslib::{ChangedPath, GitVcs, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};

#[test]
#[ignore = "real temp dir"]
fn applies_each_folders_gitignore_to_its_own_subtree() {
    let root = std::env::temp_dir().join(format!("tessera-walk-{}", std::process::id()));
    for rel in ["app/src/keep.ts", "app/src/skip.ts", "other/src/skip.ts", ".git/objects/pack.ts", "dist/x.ts", "README"] {
        fs::create_dir_all(root.join(rel).parent().unwrap()).unwrap();
        fs::write(root.join(rel), "x").unwrap();
    }
    fs::write(root.join("app/.gitignore"), "src/skip.ts\n").unwrap();
    let mut files = scan_directory_walk(&GitVcs::default(), &crate::DiskFileSource, &root, &ScanConfig::default(), None, None);
    files.sort();
    assert_eq!(files, ["app/src/keep.ts", "other/src/skip.ts"]);
    fs::remove_dir_all(&root).unwrap();
}

/// A `Vcs` that knows no repository but names one rule file for every folder.
struct NamesRuleFile(PathBuf);

impl Vcs for NamesRuleFile {
    fn ignore_rule_files(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> {
        Ok(vec![self.0.clone()])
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

mod integration {
    use super::*;

    #[test]
    #[ignore = "real temp dir"]
    fn scan_directory_walk_counts_every_ignored_path_as_data() {
        let tree = shared::test_repo::TempDir::new("walk-ignored-data");
        for rel in ["node_modules/x.js", "gen/a.rs", "gen/b.rs", "secret.rs", "src/main.rs"] {
            fs::create_dir_all(tree.path.join(rel).parent().unwrap()).unwrap();
            fs::write(tree.path.join(rel), "x").unwrap();
        }
        fs::write(tree.path.join(".gitignore"), "gen/\nsecret.rs\n").unwrap();
        let mut stats = crate::discover::ScanSkipStats::default();
        scan_directory_walk(&GitVcs::default(), &crate::DiskFileSource, &tree.path, &ScanConfig::default(), None, Some(&mut stats));
        assert_eq!((stats.ignored_paths, stats.ignored_data), (3, 3));
    }

    #[test]
    #[ignore = "real temp dir"]
    fn scan_directory_walk_asks_the_vcs_it_is_given() {
        let base = std::env::temp_dir().join(format!("tessera-walk-fake-{}", std::process::id()));
        for rel in ["tree/skip/a.ts", "tree/keep/a.ts"] {
            fs::create_dir_all(base.join(rel).parent().unwrap()).unwrap();
            fs::write(base.join(rel), "x").unwrap();
        }
        fs::write(base.join("rules"), "skip/\n").unwrap();
        let vcs = NamesRuleFile(base.join("rules"));
        let files = scan_directory_walk(&vcs, &crate::DiskFileSource, &base.join("tree"), &ScanConfig::default(), None, None);
        fs::remove_dir_all(&base).unwrap();
        assert_eq!(files, ["keep/a.ts"]);
    }
}
