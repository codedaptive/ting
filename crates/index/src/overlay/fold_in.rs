use std::cell::Cell;
use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::fold_start::fold_start;
use super::fold_stamp::fold_stamp;
use super::overlay_error::OverlayError;
use super::write_fold_mark::write_fold_mark;
use super::FOLD_IN_KEY;
use crate::project_index::{settle_search, sync_project_with_store_counted};
use crate::{now_ms, IndexOptions, IndexProgress, SyncResult};
use ::repo_state::Vcs;
use ::search::search::corpus::SearchWriter;
use ::source_files::ScanConfig;
use ::store::{Store, StoreError};

pub fn fold_in(
    root: &Path,
    store: &Store,
    vcs: &dyn Vcs,
    options: &IndexOptions,
    search: &mut Option<SearchWriter>,
    progress: &mut dyn FnMut(&IndexProgress),
    cancel: Option<&AtomicBool>,
) -> Result<Option<SyncResult>, OverlayError> {
    let updated_at = options.indexed_at.unwrap_or_else(now_ms);
    let folder =
        options.scan.as_ref().map_or_else(|| ScanConfig::default().index_folder, |scan| scan.index_folder.clone());
    let resumed = store.metadata(FOLD_IN_KEY).map_err(OverlayError::Store)?.is_some_and(|mark| !mark.is_empty());
    let Some(mut plan) = fold_start(store, vcs, root, &folder, updated_at)? else {
        return Ok(None);
    };
    let begun = Cell::new(false);
    let begin = || -> Result<(), StoreError> {
        store.begin_index_job(updated_at)?;
        write_fold_mark(store, &plan.from, &plan.changes.changed, updated_at)?;
        begun.set(true);
        Ok(())
    };
    let step_begin: Option<&dyn Fn() -> Result<(), StoreError>> = if plan.begun { None } else { Some(&begin) };
    let sync_options = IndexOptions { git: None, job_step: true, step_begin, ..options.clone() };
    let (mut result, not_indexed) =
        sync_project_with_store_counted(root, store, search, &plan.changes, &sync_options, progress, cancel)
            .map_err(|error| OverlayError::Store(error.error))?;
    plan.begun |= begun.get();
    if result.success && !result.cancelled {
        search_before_finish(store, search, resumed, &mut result.warnings);
        fold_stamp(store, vcs, root, &folder, &plan, &result.failed, not_indexed.as_ref(), updated_at)?;
    }
    Ok(Some(result))
}

/// Brings the writer in `search`, if any, up to `store` before the fold's finish: rebuilt from the store and stamped
/// (`rebuild_search`) when `resumed`, else stamped at the store's content revision now (`stamp_batch`); on a warning,
/// pushes it to `warnings` and discards and drops the writer (`settle_search`), adding its discard warning.
fn search_before_finish(store: &Store, search: &mut Option<SearchWriter>, resumed: bool, warnings: &mut Vec<String>) {
    let Some(warning) = search.as_mut().and_then(|writer| {
        if resumed {
            crate::rebuild_search(store, writer)
        } else {
            crate::stamp_batch(store, writer)
        }
    }) else {
        return;
    };
    warnings.push(warning);
    warnings.extend(settle_search(search.take(), store.path(), true).1);
}
