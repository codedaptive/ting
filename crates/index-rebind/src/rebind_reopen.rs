//! `rebind_reopen`: the reopen half of a sync's rebind, with its synthesis check.

use index_sync::check_synthesis;
use index_sync::SyncRun;
use graph_data::GraphError;

/// The reopen half of `rebind_step`: `resurrect` turns edges back into pending references and returns the files
/// they sit in; each of those files, in order, goes through `check_synthesis` (content `None`, as for a reopen),
/// because synthesis may have read it, marking synthesis pending into `pending`; then `requeue` makes the parked
/// references pending again. The requeued parked references return only a count, so their files are not checked
/// (the fork's rebind checks none). An error from any step is returned and ends the reopen there.
pub(super) fn rebind_reopen(
    resurrect: impl FnOnce() -> Result<Vec<String>, GraphError>,
    marks: &SyncRun<'_, impl graph_api::SyncReads + graph_api::MetadataWrites>,
    pending: &mut bool,
    requeue: impl FnOnce() -> Result<(), GraphError>,
) -> Result<(), GraphError> {
    for file in resurrect()? {
        check_synthesis(marks, pending, &file, None)?;
    }
    requeue()
}
