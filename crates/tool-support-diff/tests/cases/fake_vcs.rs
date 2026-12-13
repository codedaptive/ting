use ::ccvcslib::{
    ChangedPath, Changes, ChangesSince, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles,
};
use std::cell::RefCell;
use std::collections::VecDeque;
use std::path::{Path, PathBuf};

pub(super) struct FakeVcs {
    pub resolution: Result<Option<Revision>, VcsError>,
    pub ancestor: Result<Option<Revision>, VcsError>,
    pub answers: RefCell<VecDeque<Result<Option<Changes>, VcsError>>>,
    pub tracked: Result<bool, VcsError>,
    pub calls: RefCell<Vec<ChangesSince>>,
}

impl Default for FakeVcs {
    fn default() -> Self {
        Self {
            resolution: Ok(Some(Revision("head-id".into()))),
            ancestor: Ok(Some(Revision("merge-id".into()))),
            answers: RefCell::new(VecDeque::new()),
            tracked: Ok(false),
            calls: RefCell::new(vec![]),
        }
    }
}

impl Vcs for FakeVcs {
    fn resolve_revision(&self, _: &Path, _: &str) -> Result<Option<Revision>, VcsError> {
        match &self.resolution {
            Ok(r) => Ok(r.clone()),
            Err(_) => Err(VcsError::Unavailable),
        }
    }
    fn common_ancestor(&self, _: &Path, _: &str) -> Result<Option<Revision>, VcsError> {
        match &self.ancestor {
            Ok(r) => Ok(r.clone()),
            Err(_) => Err(VcsError::Unavailable),
        }
    }
    fn changes(&self, _: &Path, since: &ChangesSince) -> Result<Option<Changes>, VcsError> {
        self.calls.borrow_mut().push(since.clone());
        self.answers.borrow_mut().pop_front().expect("unexpected changes call")
    }
    fn tracked_changes(&self, _: &Path) -> Result<bool, VcsError> {
        match self.tracked {
            Ok(v) => Ok(v),
            Err(_) => Err(VcsError::Unavailable),
        }
    }
    fn revision(&self, _: &Path) -> Result<Revision, VcsError> {
        unimplemented!()
    }
    fn changed_between(&self, _: &Path, _: &Revision, _: &Revision) -> Result<Vec<ChangedPath>, VcsError> {
        unimplemented!()
    }
    fn dirty_paths(&self, _: &Path) -> Result<Vec<String>, VcsError> {
        unimplemented!()
    }
    fn files(&self, _: &Path) -> Result<WorkingCopyFiles, VcsError> {
        unimplemented!()
    }
    fn is_ignored(&self, _: &Path, _: &Path) -> Result<bool, VcsError> {
        unimplemented!()
    }
    fn ignored_folders(&self, _: &Path) -> Result<Vec<String>, VcsError> {
        unimplemented!()
    }
    fn ignore_rule_files(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> {
        unimplemented!()
    }
    fn nested_repositories(&self, _: &Path) -> Result<Vec<String>, VcsError> {
        unimplemented!()
    }
    fn untracked_folders(&self, _: &Path) -> Result<Vec<String>, VcsError> {
        unimplemented!()
    }
    fn shared_store(&self, _: &Path) -> Result<PathBuf, VcsError> {
        unimplemented!()
    }
    fn sibling_working_copies(&self, _: &Path) -> Result<Vec<SiblingWorkingCopy>, VcsError> {
        unimplemented!()
    }
    fn working_copy_root(&self, _: &Path) -> Result<PathBuf, VcsError> {
        unimplemented!()
    }
    fn revision_distance(&self, _: &Path, _: &Revision, _: &Revision) -> Result<u64, VcsError> {
        unimplemented!()
    }
}
