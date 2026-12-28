// codechi:test zut
use std::path::{Path, PathBuf};

use ::ccvcslib::{ChangedPath, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};
use ::shared::test_support::{FileSourceFixture, MemoryFileSource, TempDir};
use ::shared::Language;
use ::source_files::hash_content;
use crate::project::test_project::file_record;
use super::stale_unless_left_out_with;

struct SparseHead(PathBuf, Option<VcsError>);

impl Vcs for SparseHead {
    fn working_copy_root(&self, _: &Path) -> Result<PathBuf, VcsError> {
        match &self.1 {
            Some(VcsError::NotAWorkingCopy) => Err(VcsError::NotAWorkingCopy),
            Some(VcsError::Unavailable) => Err(VcsError::Unavailable),
            Some(VcsError::Failed(message)) => Err(VcsError::Failed(message.clone())),
            Some(_) => unreachable!(),
            None => Ok(self.0.clone()),
        }
    }
    fn sparse_leaves_out(&self, _: &Path, path: &str) -> Result<bool, VcsError> {
        if path.starts_with("faulty/") {
            return Err(VcsError::Unavailable);
        }
        Ok(path.starts_with("left/"))
    }
    fn revision(&self, _: &Path) -> Result<Revision, VcsError> { unimplemented!() }
    fn changed_between(&self, _: &Path, _: &Revision, _: &Revision) -> Result<Vec<ChangedPath>, VcsError> { unimplemented!() }
    fn dirty_paths(&self, _: &Path) -> Result<Vec<String>, VcsError> { unimplemented!() }
    fn files(&self, _: &Path) -> Result<WorkingCopyFiles, VcsError> { unimplemented!() }
    fn is_ignored(&self, _: &Path, _: &Path) -> Result<bool, VcsError> { unimplemented!() }
    fn ignored_folders(&self, _: &Path) -> Result<Vec<String>, VcsError> { unimplemented!() }
    fn ignore_rule_files(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> { unimplemented!() }
    fn nested_repositories(&self, _: &Path) -> Result<Vec<String>, VcsError> { unimplemented!() }
    fn untracked_folders(&self, _: &Path) -> Result<Vec<String>, VcsError> { unimplemented!() }
    fn shared_store(&self, _: &Path) -> Result<PathBuf, VcsError> { unimplemented!() }
    fn sibling_working_copies(&self, _: &Path) -> Result<Vec<SiblingWorkingCopy>, VcsError> { unimplemented!() }
    fn revision_distance(&self, _: &Path, _: &Revision, _: &Revision) -> Result<u64, VcsError> { unimplemented!() }
}

#[test]
fn left_out_paths_are_never_stale_and_held_paths_are_judged_by_the_source() {
    let dir = TempDir::new("stale-unless-left-out");
    let mut fixture = FileSourceFixture::contract();
    fixture.files.extend([
        ("left/b.rs".into(), b"changed".to_vec()),
        ("held/a.rs".into(), b"changed".to_vec()),
    ]);
    let files = MemoryFileSource::from_fixture(&dir.path, &fixture, None, false);
    let vcs = SparseHead(dir.path.clone(), None);
    let sparse = ::repo_state::root_prefix(&vcs, &dir.path);
    for (path, indexed, expected) in [
        ("left/b.rs", "indexed", false),
        ("held/a.rs", "indexed", true),
        ("held/a.rs", "changed", false),
        ("held/gone.rs", "indexed", true),
    ] {
        let mut record = file_record(path, Language::Rust, 1);
        record.content_hash = hash_content(indexed);
        assert_eq!(
            stale_unless_left_out_with(&vcs, &files, sparse.as_ref(), path, Some(&record), &dir.join(path)),
            expected,
            "{path}: {indexed}"
        );
    }
}

#[test]
fn unknown_sparse_membership_is_not_stale_but_plain_folders_use_the_file_source() {
    let dir = TempDir::new("stale-unless-left-out-errors");
    let mut fixture = FileSourceFixture::contract();
    fixture.files.extend([
        ("held/a.rs".into(), b"changed".to_vec()),
        ("faulty/a.rs".into(), b"changed".to_vec()),
    ]);
    let files = MemoryFileSource::from_fixture(&dir.path, &fixture, None, false);
    let mut failures = Vec::new();
    for (name, error, path, indexed, expected) in [
        ("unavailable root, changed", Some(VcsError::Unavailable), "held/a.rs", "indexed", false),
        ("failed root, missing", Some(VcsError::Failed("denied".into())), "held/gone.rs", "indexed", false),
        ("sparse query error, changed", None, "faulty/a.rs", "indexed", false),
        ("plain folder, changed", Some(VcsError::NotAWorkingCopy), "held/a.rs", "indexed", true),
        ("plain folder, unchanged", Some(VcsError::NotAWorkingCopy), "held/a.rs", "changed", false),
    ] {
        let vcs = SparseHead(dir.path.clone(), error);
        let sparse = ::repo_state::root_prefix(&vcs, &dir.path);
        let mut record = file_record(path, Language::Rust, 1);
        record.content_hash = hash_content(indexed);
        let actual = stale_unless_left_out_with(&vcs, &files, sparse.as_ref(), path, Some(&record), &dir.join(path));
        if actual != expected {
            failures.push((name, actual, expected));
        }
    }
    assert!(failures.is_empty(), "case failures (name, actual, expected): {failures:?}");
}
