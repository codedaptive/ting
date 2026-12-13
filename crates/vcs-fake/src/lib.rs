//! An in-memory repository. The default has no client until a checkout is created.
//! A test can override individual reads to inject failures and inspect the questions asked.
mod model;
mod history;
mod files;
mod vcs;
use ccvcslib::{ChangedPath, Changes, ChangesSince, Revision, SiblingWorkingCopy, UncommittedPath, VcsError};
use std::cell::RefCell;
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use model::Model;

type Answer<T> = Result<T, VcsError>;
type Lookup<T> = Box<dyn Fn(&Path) -> Answer<T>>;
type Diff = Box<dyn Fn(&Path, &Revision, &Revision) -> Answer<Vec<ChangedPath>>>;

/// Mutable checkout state, optional read overrides and observations of calls made by the consumer.
#[derive(Default)]
pub struct Repository {
    pub model: RefCell<Model>,
    pub marker: Option<Answer<ccvcslib::WorktreeLink>>,
    pub revision: Option<Answer<Revision>>,
    pub changed_between: Option<Diff>,
    pub dirty_paths: Option<Answer<Vec<String>>>,
    pub working_copy_root: Option<Lookup<PathBuf>>,
    pub shared_store: Option<Lookup<PathBuf>>,
    pub sibling_working_copies: Option<Lookup<Vec<SiblingWorkingCopy>>>,
    pub resolution: Option<Answer<Option<Revision>>>,
    pub ancestor: Option<Answer<Option<Revision>>>,
    pub tracked: Option<Answer<bool>>,
    pub changes: Option<Answer<Option<Changes>>>,
    pub answers: RefCell<VecDeque<Answer<Option<Changes>>>>,
    pub uncommitted: Option<Answer<Vec<UncommittedPath>>>,
    pub text: Option<Answer<Option<String>>>,
    pub calls: RefCell<Vec<(&'static str, PathBuf)>>,
    pub asked: RefCell<Vec<ChangesSince>>,
    pub file_reads: RefCell<Vec<(PathBuf, String, String)>>,
}

/// Filesystem changes between calls to the VCS. Paths are relative to the checkout.
pub enum Step<'a> {
    Write(&'a str, &'a str),
    Remove(&'a str),
    Ignore(&'a str),
    LeaveOut(&'a str),
    Link(&'a Path),
    BrokenMarker,
}

impl Repository {
    /// Apply one filesystem event. Only a broken marker can be set outside a checkout.
    pub fn apply(&self, root: &Path, step: Step<'_>) -> Answer<()> {
        self.model.borrow_mut().apply(root, step)
    }

    fn record(&self, name: &'static str, dir: &Path) {
        self.calls.borrow_mut().push((name, dir.to_owned()));
    }
}
