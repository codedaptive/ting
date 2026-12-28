use super::FileSnapshot;
use ::server_core::projects::ProjectHandle;
use ::graph::disk::path_within_root_in;
use ::shared::FileSourceError;
use crate::explore::dedup::file_fingerprint;
use ::tool_support::completeness::stale_files_with;
use ::tool_support::handlers::xiu::{left_out_flat, stale_unless_left_out};
use ::tool_support::project::IndexedProject;

pub(crate) fn read_explore_file(
    project: &IndexedProject,
    path: &str,
) -> Result<FileSnapshot, String> {
    let files = project.file_source();
    let record = project
        .graph()
        .store()
        .file_by_path(path)
        .map_err(|e| e.to_string())?;
    if left_out_flat(project, path) {
        return Ok(FileSnapshot {
            text: String::new(),
            fingerprint: file_fingerprint(""),
            stale: false,
        });
    }
    let Some(full) = path_within_root_in(files, project.root(), path) else {
        return match record {
            Some(record) if !stale_files_with(files, project.root(), std::slice::from_ref(&record)).is_empty() => {
                Ok(FileSnapshot { text: String::new(), fingerprint: file_fingerprint(""), stale: true })
            }
            _ => Err(format!("source file `{path}` is missing, unreadable or outside the project root")),
        };
    };
    let bytes = files
        .read_file(&full, u64::MAX)
        .map_err(|e| match e {
            FileSourceError::Io(e) => format!("reading source `{path}`: {e}"),
            e => format!("reading source `{path}`: {e:?}"),
        })?
        .bytes
        .ok_or_else(|| format!("reading source `{path}`: not read whole"))?;
    let text =
        String::from_utf8(bytes).map_err(|e| format!("reading source `{path}` as UTF-8: {e}"))?;
    let stale = record.is_some_and(|r| stale_unless_left_out(project, path, Some(&r), &full));
    let fingerprint = file_fingerprint(&text);
    Ok(FileSnapshot {
        text,
        fingerprint,
        stale,
    })
}
