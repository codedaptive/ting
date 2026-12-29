use ::graph::disk::path_within_root_in;
use ::server_core::projects::ProjectHandle;
use ::shared::{EntryKind, FileSourceError};
use ::tool_support::handlers::xiu::{path_read, PathRead};
use ::tool_support::folder::SparseTop;
use ::tool_support::project::IndexedProject;

pub(crate) fn explore_file_exists(
    project: &IndexedProject,
    top: &SparseTop,
    path: &str,
) -> Result<bool, String> {
    match path_read(project, top, path) {
        PathRead::Unread(_) => return Ok(false),
        PathRead::View(bytes) => return Ok(bytes.is_some()),
        PathRead::Folder => {}
    }
    let files = project.file_source();
    match files.metadata(&project.root().join(path)) {
        Ok(meta) => Ok(meta.kind == EntryKind::File && path_within_root_in(files, project.root(), path).is_some()),
        Err(FileSourceError::NotFound | FileSourceError::NotAFile) => Ok(false),
        Err(FileSourceError::Io(error)) => Err(format!("checking source `{path}`: {error}")),
        Err(error) => Err(format!("checking source `{path}`: {error:?}")),
    }
}
