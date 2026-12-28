use ::graph::disk::path_within_root_in;
use ::server_core::projects::ProjectHandle;
use ::shared::{EntryKind, FileSourceError};
use ::tool_support::handlers::xiu::left_out_flat;
use ::tool_support::project::IndexedProject;
pub(crate) fn explore_file_exists(project: &IndexedProject, path: &str) -> Result<bool, String> {
    if left_out_flat(project, path) {
        return Ok(false);
    }
    let files = project.file_source();
    match files.metadata(&project.root().join(path)) {
        Ok(meta) => Ok(meta.kind == EntryKind::File && path_within_root_in(files, project.root(), path).is_some()),
        Err(FileSourceError::NotFound | FileSourceError::NotAFile) => Ok(false),
        Err(FileSourceError::Io(error)) => Err(format!("checking source `{path}`: {error}")),
        Err(error) => Err(format!("checking source `{path}`: {error:?}")),
    }
}
