// codechi:test zit
use std::fs;
use std::path::{Path, PathBuf};

use crate::discover::git_visible_files;
use crate::discover::ScanConfig;
use ccvcslib::{ChangedPath, GitVcs, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};

struct TracksOneFile {
    root: PathBuf,
    failed_listing: Option<PathBuf>,
}

impl Vcs for TracksOneFile {
    fn working_copy_root(&self, _: &Path) -> Result<PathBuf, VcsError> {
        Ok(self.root.clone())
    }
    fn files(&self, dir: &Path) -> Result<WorkingCopyFiles, VcsError> {
        let mut listing = WorkingCopyFiles { tracked: vec!["a.ts".into()], ..WorkingCopyFiles::default() };
        if dir == self.root && self.failed_listing.is_some() {
            listing.untracked.push("clone/".into());
        }
        Ok(listing)
    }
    fn own_repository(&self, _: &Path) -> Result<ccvcslib::OwnRepository, VcsError> {
        Ok(ccvcslib::OwnRepository::Embedded)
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
    fn ignored_folders(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        if self.failed_listing.as_deref() == Some(dir) {
            return Err(VcsError::Failed("ignored listing failed".into()));
        }
        Ok(Vec::new())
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

    #[test]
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
    fn git_visible_files_asks_the_vcs_it_is_given() {
        let root = std::env::temp_dir().join(format!("tessera-visible-fake-{}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        let vcs = TracksOneFile { root: root.clone(), failed_listing: None };
        let files = git_visible_files(&vcs, &crate::DiskFileSource, &root, &ScanConfig::default(), None);
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(files, Some(vec!["a.ts".to_string()]));
    }

    #[test]
    fn git_visible_files_fails_before_counting_when_an_ignored_listing_fails() {
        use crate::discover::ScanSkipStats;
        use ::shared::test_support::{FileSourceFixture, MemoryFileSource};

        let root = Path::new("/repo");
        let files = MemoryFileSource::from_fixture(root, &FileSourceFixture::unnamed_contract(), None, true);
        let config = ScanConfig { include: vec!["**".into()], ..ScanConfig::default() };
        for failed in [root.to_path_buf(), root.join("clone")] {
            let vcs = TracksOneFile { root: root.to_path_buf(), failed_listing: Some(failed.clone()) };
            let mut stats = ScanSkipStats::default();
            assert_eq!(git_visible_files(&vcs, &files, root, &config, Some(&mut stats)), None, "{failed:?}");
            assert!(stats.unsupported_by_extension.is_empty());
            assert_eq!((stats.ignored_paths, stats.ignored_data, stats.not_indexed_unnamed), (0, 0, 0));
            assert_eq!((stats.passed_over_code, stats.passed_over_data), (0, 0));
            if failed == root {
                assert_eq!(git_visible_files(&vcs, &files, root, &config, None), None);
            }
            let opted_in = ScanConfig { include_ignored: vec!["repos/".into()], ..ScanConfig::default() };
            assert_eq!(git_visible_files(&vcs, &files, root, &opted_in, None), None, "{failed:?}");
        }
    }
}
