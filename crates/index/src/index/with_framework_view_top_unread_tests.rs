// codechi:test zut
use std::cell::Cell;
use std::path::{Path, PathBuf};

use super::with_framework_view::with_framework_view;
use ::repo_state::git::{temp_dir, ChangedPath, Revision, SiblingWorkingCopy, VcsError, WorkingCopyFiles};
use ::repo_state::SparseNotRead;
use ::shared::git::Vcs;

struct TopNotRead;

impl Vcs for TopNotRead {
    fn working_copy_root(&self, _: &Path) -> Result<PathBuf, VcsError> { Err(VcsError::Failed("denied".into())) }
    fn revision(&self, _: &Path) -> Result<Revision, VcsError> { Err(VcsError::Unavailable) }
    fn changed_between(&self, _: &Path, _: &Revision, _: &Revision) -> Result<Vec<ChangedPath>, VcsError> { Err(VcsError::Unavailable) }
    fn dirty_paths(&self, _: &Path) -> Result<Vec<String>, VcsError> { Err(VcsError::Unavailable) }
    fn files(&self, _: &Path) -> Result<WorkingCopyFiles, VcsError> { Err(VcsError::Unavailable) }
    fn is_ignored(&self, _: &Path, _: &Path) -> Result<bool, VcsError> { Err(VcsError::Unavailable) }
    fn ignored_folders(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> { Err(VcsError::Unavailable) }
    fn ignore_rule_files(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> { Err(VcsError::Unavailable) }
    fn nested_repositories(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> { Err(VcsError::Unavailable) }
    fn untracked_folders(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> { Err(VcsError::Unavailable) }
    fn shared_store(&self, _: &Path) -> Result<PathBuf, VcsError> { Err(VcsError::Unavailable) }
    fn sibling_working_copies(&self, _: &Path) -> Result<Vec<SiblingWorkingCopy>, VcsError> { Err(VcsError::Unavailable) }
    fn revision_distance(&self, _: &Path, _: &Revision, _: &Revision) -> Result<u64, VcsError> { Err(VcsError::Unavailable) }
}

#[test]
fn zut_with_framework_view_reads_no_working_copy_whose_top_is_not_read() {
    let root = temp_dir("framework-view-top-not-read");
    for (row, commit_tree, expected, reads) in
        [("working copy", false, Err(SparseNotRead), 0), ("commit tree", true, Ok(()), 1)]
    {
        let read = Cell::new(0);
        let answer = with_framework_view(&TopNotRead, &root, commit_tree, &["App.swift".to_string()], |_| {
            read.set(read.get() + 1);
        });
        assert_eq!(answer, expected, "{row}");
        assert_eq!(read.get(), reads, "{row}");
    }
}
