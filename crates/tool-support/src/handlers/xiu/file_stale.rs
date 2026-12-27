use super::stale_unless_left_out;
use crate::project::IndexedProject;
use std::path::Path;

pub fn file_stale(project: &IndexedProject, rel: &str, path: &Path) -> bool {
    let record = project.graph().store().file_by_path(rel).ok().flatten();
    stale_unless_left_out(project, rel, record.as_ref(), path)
}
