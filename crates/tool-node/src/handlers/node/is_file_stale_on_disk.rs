use ::server_core::projects::ProjectHandle;
use ::tool_support::completeness::stale_files;
use ::tool_support::project::IndexedProject;

pub fn is_file_stale_on_disk(project: &IndexedProject, rel_path: &str) -> bool {
    let Ok(Some(record)) = project.graph().store().file_by_path(rel_path) else {
        return false;
    };
    !stale_files(project.root(), std::slice::from_ref(&record)).is_empty()
}
