// codechi:test zut
use std::path::{Path, PathBuf};

use ccvcslib::{ChangedPath, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};
use shared::test_support::{FileSourceFixture, MemoryFileSource};

use super::{scan_directory_with, ScanConfig, ScanSkipStats};

struct ListedFiles(PathBuf);

impl Vcs for ListedFiles {
    fn working_copy_root(&self, _: &Path) -> Result<PathBuf, VcsError> {
        Ok(self.0.clone())
    }
    fn files(&self, _: &Path) -> Result<WorkingCopyFiles, VcsError> {
        Ok(WorkingCopyFiles {
            tracked: vec!["keep.rs".into(), "script".into(), "missing".into(), "notes.txt".into()],
            ..WorkingCopyFiles::default()
        })
    }
    fn ignored_folders(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> {
        Ok(vec!["hidden/".into()])
    }
    fn ignore_rule_files(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> {
        Ok(vec![])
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

#[test]
fn scan_directory_with_uses_the_supplied_listing_and_source() {
    let root = Path::new("/nonexistent-tessera-discover/supplied-vcs");
    let vcs = ListedFiles(root.to_path_buf());
    for (script, dirs, expected, ignored) in [
        (true, vec!["hidden".into()], vec!["keep.rs", "script"], 1),
        (false, vec![], vec!["keep.rs"], 0),
    ] {
        let mut entries = vec![("keep.rs".into(), vec![]), ("notes.txt".into(), vec![])];
        if script {
            entries.push(("script".into(), b"#!/usr/bin/env python3\n".to_vec()));
        }
        let fixture = FileSourceFixture {
            files: entries,
            links: vec![],
            dirs,
            others: vec![],
            unnamed: vec![],
            unnamed_links: vec![],
        };
        let files = MemoryFileSource::from_fixture(root, &fixture, None, true);
        let mut stats = ScanSkipStats::default();
        assert_eq!(scan_directory_with(&vcs, &files, root, &ScanConfig::default(), None, Some(&mut stats)), expected);
        assert_eq!((stats.ignored_paths, stats.ignored_data), (ignored, ignored));
    }
}
