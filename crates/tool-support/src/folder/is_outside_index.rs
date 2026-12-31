use ::server_core::projects::ProjectHandle;

use super::is_outside_folder;
use crate::project::IndexedProject;

pub fn is_outside_index(project: &IndexedProject, path: &str) -> bool {
    !project.has_base() && is_outside_folder(ProjectHandle::root(project), path)
}
