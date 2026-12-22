// codechi:test zit
use std::fs;
use std::path::{Path, PathBuf};

use crate::discover::build_default_ignore_with;
use ccvcslib::{ChangedPath, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};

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
    fn build_default_ignore_with_asks_the_vcs_it_is_given() {
        let base = std::env::temp_dir().join(format!("tessera-default-ignore-with-{}", std::process::id()));
        fs::create_dir_all(&base).unwrap();
        fs::write(base.join("rules"), "built/\n").unwrap();
        let ig = build_default_ignore_with(&NamesRuleFile(base.join("rules")), &crate::DiskFileSource, &base.join("absent"));
        fs::remove_dir_all(&base).unwrap();
        for (path, ignored) in [("built/x.ts", true), ("src/a.ts", false)] {
            assert_eq!(ig.ignores(path), ignored, "{path}");
        }
    }
}
