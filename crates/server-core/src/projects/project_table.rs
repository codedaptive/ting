use super::status_open::StatusOpen;
use super::project_id::ProjectId;
use super::{OpenProject, ProjectHandle};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Weak;

#[derive(Default)]
pub(super) struct ProjectTable {
    pub(super) rows: Vec<OpenProject>,
    pub(super) opening: HashSet<ProjectId>,
    pub(super) file_fences: Vec<PathBuf>,
    pub(super) fences: Vec<ProjectId>,
    pub(super) status_opening: HashMap<ProjectId, bool>,
    pub(super) status: Vec<StatusOpen>,
    pub(super) releasing: Vec<ProjectId>,
    pub(super) status_retired: Vec<(ProjectId, Vec<PathBuf>, Weak<dyn ProjectHandle>)>,
    pub(super) closed: bool,
}
