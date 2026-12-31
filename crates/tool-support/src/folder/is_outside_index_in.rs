use ::server_core::projects::ProjectHandle;

use super::{is_outside_folder_in, SparseTop};
use crate::project::IndexedProject;

pub fn is_outside_index_in(project: &IndexedProject, top: &SparseTop, path: &str) -> bool {
    !project.has_base() && is_outside_folder_in(ProjectHandle::root(project), top, path)
}
