use std::cell::RefCell;
use std::path::{Path, PathBuf};

use super::{
    ChangedPath, IgnoreRuleFile, Lineage, Revision, SiblingWorkingCopy, VcsError, WorkingCopyFiles,
};
use ::vcs::{ConfigSetting, RevisionEntry, TrackedEntry};

#[allow(clippy::type_complexity)]
pub struct FakeVcs {
    pub revision: Box<dyn Fn(&Path) -> Result<Revision, VcsError>>,
    pub changed_between:
        Box<dyn Fn(&Path, &Revision, &Revision) -> Result<Vec<ChangedPath>, VcsError>>,
    pub file_at_revision: Box<dyn Fn(&Path, &Revision, &str) -> Result<Option<String>, VcsError>>,
    pub files_at_revision: Box<dyn Fn(&Path, &Revision) -> Result<Vec<RevisionEntry>, VcsError>>,
    pub dirty_paths: Box<dyn Fn(&Path) -> Result<Vec<String>, VcsError>>,
    pub files: Box<dyn Fn(&Path) -> Result<WorkingCopyFiles, VcsError>>,
    pub tracked_entries: Box<dyn Fn(&Path) -> Result<Vec<TrackedEntry>, VcsError>>,
    pub ignore_rule_files: Box<dyn Fn(&Path) -> Result<Vec<PathBuf>, VcsError>>,
    pub ignore_rule_files_by_role: Box<dyn Fn(&Path) -> Result<Vec<IgnoreRuleFile>, VcsError>>,
    pub shared_store: Box<dyn Fn(&Path) -> Result<PathBuf, VcsError>>,
    pub sibling_working_copies: Box<dyn Fn(&Path) -> Result<Vec<SiblingWorkingCopy>, VcsError>>,
    pub working_copy_root: Box<dyn Fn(&Path) -> Result<PathBuf, VcsError>>,
    pub is_sparse: Box<dyn Fn(&Path) -> Result<bool, VcsError>>,
    pub sparse_leaves_out: Box<dyn Fn(&Path, &str) -> Result<bool, VcsError>>,
    pub revision_distance: Box<dyn Fn(&Path, &Revision, &Revision) -> Result<u64, VcsError>>,
    pub lineage: Box<dyn Fn(&Path) -> Result<Lineage, VcsError>>,
    pub config_origin: Box<dyn Fn(&Path, &str) -> Result<Option<ConfigSetting>, VcsError>>,
    pub calls: RefCell<Vec<(&'static str, PathBuf)>>,
}

/// The one place tests build a `SiblingWorkingCopy`, so a field the vcs library adds is set here once.
pub fn sibling(root: PathBuf, revision: Option<Revision>) -> SiblingWorkingCopy {
    SiblingWorkingCopy {
        root,
        revision,
        branch: None,
    }
}
