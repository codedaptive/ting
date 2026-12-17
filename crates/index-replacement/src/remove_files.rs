//! `remove_files`: take a sync's removed files out of the index, one transaction each.

use std::collections::HashSet;

use crate::remove_each::remove_each;
use crate::remove_tracked::remove_tracked;
use index_sync::SyncRun;
use graph_data::StoreBatch;
use graph_data::GraphError;
use index_sync::SyncResult;

/// Removes `paths` through `remove_each`, which keeps the per-file order: stop once the run is cancelled, mark
/// synthesis pending (into `pending`) when the file is one synthesis read or wrote, then remove the file. Each
/// removal reads the references to resurrect from the edges other files have into the file (`remove_tracked`,
/// which leaves out sources in `rewritten`), then deletes every row of the file and writes those references as
/// pending in one `Store::replace_file_rows` transaction, so a crash or a reader never sees the rows gone and the
/// references missing. Counts the nodes deleted and the references written into `result` and adds the path to
/// `result.removed`. A store error ends the loop with that error; the files removed before it stay removed.
pub fn remove_files(
    run: &SyncRun<'_, impl graph_api::IndexRead + graph_api::IndexWrite>,
    paths: Vec<String>,
    rewritten: &HashSet<String>,
    result: &mut SyncResult,
    pending: &mut bool,
) -> Result<(), GraphError> {
    remove_each(paths, || run.cancelled(), run, pending, |path| {
        let references = remove_tracked(run.store, &path, rewritten)?;
        let batch = StoreBatch { references: &references, ..StoreBatch::default() };
        let report = run.store.replace_file_rows(&[path.as_str()], &batch)?;
        result.nodes_removed += report.deleted_nodes;
        result.references_resurrected += references.len();
        result.removed.push(path);
        Ok(())
    })
}
