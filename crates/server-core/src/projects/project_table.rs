use super::OpenProject;
use std::collections::HashSet;
use std::path::PathBuf;

#[derive(Default)]
pub(super) struct ProjectTable {
    pub(super) rows: Vec<OpenProject>,
    pub(super) opening: HashSet<(PathBuf, Option<String>)>,
    pub(super) fences: Vec<(PathBuf, Option<String>)>,
    pub(super) closed: bool,
}
