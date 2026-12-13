//! Revision and change queries for one working directory.

use crate::Answer;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChangeKind {
    Added,
    Changed,
    Deleted,
    Renamed { from: String },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangedPath {
    pub path: String,
    pub kind: ChangeKind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Changes {
    pub paths: Vec<ChangedPath>,
    /// Paths are still useful if the patch could not be read.
    pub patch: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ChangesSince {
    Revision(String),
    LastRevision,
}

/// Read history relative to the directory selected by the caller.
pub trait History {
    /// Read the checked-out commit id.
    fn revision(&self) -> Answer<String>;
    /// Resolve a name to a commit, returning none for an unknown or option-like name.
    fn resolve_revision(&self, name: &str) -> Answer<Option<String>>;
    /// Find the merge base of HEAD and a named revision.
    fn common_ancestor(&self, name: &str) -> Answer<Option<String>>;
    /// List root-relative changes between two commit ids.
    fn changed_between(&self, from: &str, to: &str) -> Answer<Vec<ChangedPath>>;
    /// Read tracked changes and their patch, or none for a parentless last commit.
    fn changes(&self, since: &ChangesSince) -> Answer<Option<Changes>>;
    /// Read a file at a commit, returning none when absent.
    fn file_at_revision(&self, id: &str, path: &str) -> Answer<Option<String>>;
    /// List the paths in a commit.
    fn files_at_revision(&self, id: &str) -> Answer<Vec<String>>;
}
