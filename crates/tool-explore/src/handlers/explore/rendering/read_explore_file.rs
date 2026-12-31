use super::FileSnapshot;
use ::server_core::projects::ProjectHandle;
use ::graph::disk::path_within_root_in;
use ::shared::FileSourceError;
use crate::explore::dedup::file_fingerprint;
use ::tool_support::completeness::stale_records_with;
use ::tool_support::handlers::xiu::{path_read, stale_unless_left_out, PathRead};
use ::tool_support::folder::SparseTop;
use ::tool_support::project::IndexedProject;

pub(crate) fn read_explore_file(
    project: &IndexedProject,
    top: &SparseTop,
    path: &str,
) -> Result<Option<FileSnapshot>, String> {
    let files = project.file_source();
    let record = project
        .graph()
        .store()
        .file_by_path(path)
        .map_err(|e| e.to_string())?;
    match path_read(project, top, path) {
        PathRead::Unread(_) => return Ok(None),
        PathRead::View(Some(bytes)) => return snapshot_of(path, bytes, false).map(Some),
        PathRead::View(None) => return Err(missing(path)),
        PathRead::Folder => {}
    }
    let Some(full) = path_within_root_in(files, project.root(), path) else {
        if stale_records_with(files, project.root(), top, record.as_slice()).is_empty() {
            return Err(missing(path));
        }
        return snapshot_of(path, Vec::new(), true).map(Some);
    };
    let bytes = files
        .read_file(&full, u64::MAX)
        .map_err(|e| match e {
            FileSourceError::Io(e) => format!("reading source `{path}`: {e}"),
            e => format!("reading source `{path}`: {e:?}"),
        })?
        .bytes
        .ok_or_else(|| format!("reading source `{path}`: not read whole"))?;
    let stale = record.is_some_and(|r| stale_unless_left_out(project, top, path, Some(&r), &full));
    snapshot_of(path, bytes, stale).map(Some)
}

fn missing(path: &str) -> String {
    format!("source file `{path}` is missing, unreadable or outside the project root")
}

fn snapshot_of(path: &str, bytes: Vec<u8>, stale: bool) -> Result<FileSnapshot, String> {
    let text =
        String::from_utf8(bytes).map_err(|e| format!("reading source `{path}` as UTF-8: {e}"))?;
    let fingerprint = file_fingerprint(&text);
    Ok(FileSnapshot {
        text,
        fingerprint,
        stale,
    })
}
