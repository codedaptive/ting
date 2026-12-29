use ::server_core::projects::ProjectHandle;
use ::tool_support::completeness::stale_records_with;
use ::tool_support::folder::SparseTop;
use ::tool_support::project::IndexedProject;

pub fn is_file_stale_on_disk(project: &IndexedProject, top: &SparseTop, rel_path: &str) -> bool {
    let Ok(Some(record)) = project.graph().store().file_by_path(rel_path) else {
        return false;
    };
    !stale_records_with(project.file_source(), project.root(), top, &[record]).is_empty()
}
