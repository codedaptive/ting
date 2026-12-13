//! In-memory checkouts with independent indexes and a shared history for linked trees.
mod model;
mod history;
mod patch;
mod files;
mod vcs;

use ccvcslib::{ChangesSince, Revision, VcsError};
use model::Model;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use vcs_steps::Step;

type Answer<T> = Result<T, VcsError>;

/// Repository state and a record of the requests made by its clients.
#[derive(Default)]
pub struct Repository {
    model: RefCell<Model>,
    failures: RefCell<BTreeMap<PathBuf, BTreeMap<&'static str, VcsError>>>,
    pub calls: RefCell<Vec<(&'static str, PathBuf)>>,
    pub asked: RefCell<Vec<ChangesSince>>,
    pub comparisons: RefCell<Vec<(PathBuf, Revision, Revision)>>,
    pub file_reads: RefCell<Vec<(PathBuf, String, String)>>,
}

impl Repository {
    /// Apply a checkout event. Failures persist for the specified operation and directory.
    pub fn apply(&self, root: &Path, step: Step<'_, VcsError>) -> Answer<()> {
        if let Step::Fail(method, error) = step {
            self.failures.borrow_mut().entry(root.into()).or_default().insert(method, error);
            return Ok(());
        }
        self.model.borrow_mut().apply(root, step)
    }

    fn read_changes(&self, dir: &Path, since: &ChangesSince) -> Answer<Option<ccvcslib::Changes>> {
        if matches!(since, ChangesSince::LastRevision) { self.check("changes.last_revision", dir)?; }
        let mut found = self.model.borrow().changes(dir, since)?;
        if let Some(change) = &mut found {
            if self.check("patch", dir).is_err() { change.patch = None; }
        }
        Ok(found)
    }

    fn check(&self, name: &str, dir: &Path) -> Answer<()> {
        match self.failures.borrow().get(dir).and_then(|errors| errors.get(name)) {
            Some(error) => Err(error.clone()),
            None => Ok(()),
        }
    }

    fn record(&self, name: &'static str, dir: &Path) -> Answer<()> {
        self.calls.borrow_mut().push((name, dir.to_owned()));
        self.check(name, dir)
    }
}
