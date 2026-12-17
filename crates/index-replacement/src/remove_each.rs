//! `remove_each`: the per-file order of a sync's removals.

use index_sync::check_synthesis;
use index_sync::SyncRun;
use graph_data::GraphError;

/// For each of `paths` in order, until `cancelled` answers true: `check_synthesis` marks synthesis pending (into
/// `pending`) when the file opens it, then `remove` takes the file out. The check runs first because the delete
/// takes the file's synthesis-input row with it. An error from either ends the loop with that error; the files
/// removed before it stay removed.
pub(super) fn remove_each(
    paths: Vec<String>,
    cancelled: impl Fn() -> bool,
    marks: &SyncRun<'_, impl graph_api::SyncReads + graph_api::MetadataWrites>,
    pending: &mut bool,
    mut remove: impl FnMut(String) -> Result<(), GraphError>,
) -> Result<(), GraphError> {
    for path in paths {
        if cancelled() {
            break;
        }
        check_synthesis(marks, pending, &path, None)?;
        remove(path)?;
    }
    Ok(())
}
