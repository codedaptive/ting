// codechi:test zit
#![cfg(unix)]

use std::collections::HashMap;
use std::ffi::OsString;
use std::fs;
use std::os::unix::ffi::OsStringExt;
use std::path::{Path, PathBuf};

use ccvcslib::{ChangedPath, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};
use shared::test_repo::TempDir;
use shared::test_support::{FileSourceFixture, MemoryFileSource};
use shared::EntryKind;
use source_files::{scan_directory_with, ScanConfig, ScanSkipStats};

struct FixtureVcs(Option<PathBuf>);

impl Vcs for FixtureVcs {
    fn working_copy_root(&self, _: &Path) -> Result<PathBuf, VcsError> {
        self.0.clone().ok_or(VcsError::NotAWorkingCopy)
    }

    fn files(&self, _: &Path) -> Result<WorkingCopyFiles, VcsError> {
        self.0.as_ref().ok_or(VcsError::NotAWorkingCopy)?;
        Ok(WorkingCopyFiles {
            tracked: vec![".gitignore".into(), "left/keep.rs".into(), "left/notes.json".into()],
            ..WorkingCopyFiles::default()
        })
    }

    fn ignored_folders(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> {
        self.0.as_ref().ok_or(VcsError::NotAWorkingCopy)?;
        Ok(vec!["left/hidden/".into()])
    }

    fn ignore_rule_files(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> {
        self.0.as_ref().ok_or(VcsError::NotAWorkingCopy)?;
        Ok(vec![])
    }

    fn is_ignored(&self, _: &Path, _: &Path) -> Result<bool, VcsError> {
        self.0.as_ref().ok_or(VcsError::NotAWorkingCopy)?;
        Ok(false)
    }

    fn nested_repositories(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> {
        self.0.as_ref().ok_or(VcsError::NotAWorkingCopy)?;
        Ok(vec![])
    }

    fn untracked_folders(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> {
        self.0.as_ref().ok_or(VcsError::NotAWorkingCopy)?;
        Ok(vec![])
    }

    fn revision(&self, _: &Path) -> Result<Revision, VcsError> { Err(VcsError::Unavailable) }
    fn changed_between(&self, _: &Path, _: &Revision, _: &Revision) -> Result<Vec<ChangedPath>, VcsError> {
        Err(VcsError::Unavailable)
    }
    fn dirty_paths(&self, _: &Path) -> Result<Vec<String>, VcsError> { Err(VcsError::Unavailable) }
    fn shared_store(&self, _: &Path) -> Result<PathBuf, VcsError> { Err(VcsError::Unavailable) }
    fn sibling_working_copies(&self, _: &Path) -> Result<Vec<SiblingWorkingCopy>, VcsError> {
        Err(VcsError::Unavailable)
    }
    fn revision_distance(&self, _: &Path, _: &Revision, _: &Revision) -> Result<u64, VcsError> {
        Err(VcsError::Unavailable)
    }
}

fn scan_left_out(use_git: bool) {
    let tree = TempDir::new("left-out-non-utf8");
    let root = &tree.path;
    fs::create_dir(root.join("left")).unwrap();
    fs::write(root.join("left/stray.rs"), b"fn stray() {}\n").unwrap();
    fs::write(root.join("left/stray.json"), b"{}\n").unwrap();
    #[cfg(not(target_os = "macos"))]
    fs::write(root.join("left").join(OsString::from_vec(b"\xffstray.rs".to_vec())), b"fn stray() {}\n").unwrap();

    let fixture = FileSourceFixture {
        files: vec![
            (".gitignore".into(), b"left/hidden/\n".to_vec()),
            ("left/keep.rs".into(), b"fn keep() {}\n".to_vec()),
            ("left/notes.json".into(), b"{}\n".to_vec()),
            ("left/hidden/data.json".into(), b"{}\n".to_vec()),
        ],
        links: vec![],
        dirs: vec![],
        others: vec![],
        unnamed: vec![(OsString::from_vec(b"left/\xfehead.rs".to_vec()), EntryKind::File)],
        unnamed_links: vec![],
    };
    let files = MemoryFileSource::from_fixture(root, &fixture, None, true);
    let vcs = FixtureVcs(use_git.then(|| root.to_path_buf()));
    let config = ScanConfig { include: vec!["left/*.rs".into()], ..ScanConfig::default() };
    let mut stats = ScanSkipStats::default();
    let listing = scan_directory_with(&vcs, &files, root, &config, None, Some(&mut stats));
    assert_eq!(listing, vec!["left/keep.rs"]);
    assert_eq!(stats.unsupported_by_extension, HashMap::from([(".json".to_string(), 1)]));
    assert_eq!(stats.ignored_paths, 1);
    assert_eq!(stats.passed_over_code, 0);
    assert_eq!(stats.passed_over_data, 1);
    assert_eq!(stats.not_indexed_unnamed, 1);
    assert_eq!(stats.ignored_data, 1);
}

#[test]
fn walk_reads_left_out_entries_only_from_file_source() {
    scan_left_out(false);
}

#[test]
fn git_scan_reads_left_out_entries_only_from_supplied_sources() {
    scan_left_out(true);
}
