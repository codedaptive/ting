//! Test support: a `Vcs` that answers from closures, so the logic over version-control answers runs without a
//! repository, and `sibling`, which builds the `SiblingWorkingCopy` answers tests give it.

use std::cell::RefCell;
use std::path::{Path, PathBuf};

use super::{ChangedPath, Revision, SiblingWorkingCopy, VcsError};

/// Answers each `Vcs` question it has a field for from that closure, and records every question asked as (method
/// name, folder). `FakeVcs::default()` answers everything `Err(VcsError::Unavailable)`; set the fields a test needs
/// with struct update syntax. The questions with no field (files, is_ignored, ignored_folders, ignore_rule_files,
/// nested_repositories, untracked_folders) are recorded and answered Unavailable.
#[allow(clippy::type_complexity)]
pub struct FakeVcs {
    pub revision: Box<dyn Fn(&Path) -> Result<Revision, VcsError>>,
    pub changed_between: Box<dyn Fn(&Path, &Revision, &Revision) -> Result<Vec<ChangedPath>, VcsError>>,
    pub dirty_paths: Box<dyn Fn(&Path) -> Result<Vec<String>, VcsError>>,
    pub shared_store: Box<dyn Fn(&Path) -> Result<PathBuf, VcsError>>,
    pub sibling_working_copies: Box<dyn Fn(&Path) -> Result<Vec<SiblingWorkingCopy>, VcsError>>,
    pub working_copy_root: Box<dyn Fn(&Path) -> Result<PathBuf, VcsError>>,
    pub is_sparse: Box<dyn Fn(&Path) -> Result<bool, VcsError>>,
    pub revision_distance: Box<dyn Fn(&Path, &Revision, &Revision) -> Result<u64, VcsError>>,
    pub calls: RefCell<Vec<(&'static str, PathBuf)>>,
}

/// The one place tests build a `SiblingWorkingCopy`, so a field the vcs library adds is set here once.
pub fn sibling(root: PathBuf, revision: Option<Revision>) -> SiblingWorkingCopy {
    SiblingWorkingCopy { root, revision, branch: None }
}
