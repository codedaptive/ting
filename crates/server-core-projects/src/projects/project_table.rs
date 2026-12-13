//! The state behind `OpenProjects`' lock.

use super::OpenProject;
use std::path::PathBuf;

/// The open projects in last-use order (the least recently used first, so idle ones lead), the fenced rows, and
/// whether the table is closed for good.
#[derive(Default)]
pub(super) struct ProjectTable {
    pub(super) rows: Vec<OpenProject>,
    /// One entry per running `release_fenced_in`, by canonical root and folder key: `open_in` opens none of these
    /// while any entry for it remains, so two overlapping fences on one row both hold.
    pub(super) fences: Vec<(PathBuf, Option<String>)>,
    pub(super) closed: bool,
}
