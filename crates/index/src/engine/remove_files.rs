use super::edit_scope::EditScope;
use super::remove_each::remove_each;
use super::remove_tracked::remove_tracked;
use super::replace_with_overrides::replace_with_overrides;
use super::sync_run::SyncRun;
use ::store::{StoreBatch, StoreError};
use crate::SyncResult;

pub(super) fn remove_files(
    run: &SyncRun,
    paths: Vec<String>,
    edits: &EditScope,
    result: &mut SyncResult,
    pending: &mut bool,
) -> Result<(), StoreError> {
    remove_each(&paths, run.options.files_per_batch, || run.cancelled(), run, pending, |batch| {
        let mut obsolete = Vec::new();
        let mut references = Vec::new();
        let mut names = Vec::with_capacity(batch.len());
        for path in batch {
            let (resurrected, keys) = remove_tracked(run.store, path, edits.rewritten)?;
            references.extend(resurrected);
            obsolete.extend(keys);
            names.push(path.as_str());
        }
        let rows = StoreBatch { references: &references, ..StoreBatch::default() };
        let report = replace_with_overrides(edits.layer, &obsolete, || {
            run.store.replace_file_rows(&names, &rows)
        })?;
        result.nodes_removed += report.deleted_nodes;
        result.references_resurrected += references.len();
        result.removed.extend_from_slice(batch);
        Ok(())
    })
}
