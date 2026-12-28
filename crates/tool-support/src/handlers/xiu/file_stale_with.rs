use super::stale_unless_left_out_with;
use crate::folder::SparseTop;
use crate::project::IndexedProject;
use ::shared::git::default_vcs;
use std::path::Path;

pub(super) fn file_stale_with(
    project: &IndexedProject,
    top: &SparseTop,
    rel: &str,
    path: &Path,
) -> bool {
    let record = project.graph().store().file_by_path(rel).ok().flatten();
    stale_unless_left_out_with(
        &default_vcs(),
        project.file_source(),
        top,
        rel,
        record.as_ref(),
        path,
    )
}
