use std::collections::HashSet;

use super::remove_each::remove_each;
use super::remove_tracked::remove_tracked;
use super::sync_run::SyncRun;
use ::store::{StoreBatch, StoreError};
use crate::SyncResult;

pub(super) fn remove_files(
    run: &SyncRun,
    paths: Vec<String>,
    rewritten: &HashSet<String>,
    result: &mut SyncResult,
    pending: &mut bool,
) -> Result<(), StoreError> {
    remove_each(&paths, run.options.files_per_batch, || run.cancelled(), run, pending, |batch| {
        let mut references = Vec::new();
        let mut names = Vec::with_capacity(batch.len());
        for path in batch {
            references.extend(remove_tracked(run.store, path, rewritten)?);
            names.push(path.as_str());
        }
        let rows = StoreBatch { references: &references, ..StoreBatch::default() };
        let report = run.store.replace_file_rows(&names, &rows)?;
        result.nodes_removed += report.deleted_nodes;
        result.references_resurrected += references.len();
        result.removed.extend_from_slice(batch);
        Ok(())
    })
}
