use super::stale_unless_left_out;
use crate::folder::SparseTop;
use crate::project::IndexedProject;
use std::path::Path;

pub fn file_stale(project: &IndexedProject, top: &SparseTop, rel: &str, path: &Path) -> bool {
    let record = project.graph().store().file_by_path(rel).ok().flatten();
    stale_unless_left_out(project, top, rel, record.as_ref(), path)
}
