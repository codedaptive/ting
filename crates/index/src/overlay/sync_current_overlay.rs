use std::cell::Cell;
use std::path::Path;
use std::sync::atomic::AtomicBool;
use ::shared::stop_requested;

use super::base_revision::base_revision;
use super::finish_current_layer::finish_current_layer;
use super::layer_path_after::layer_path_after;
use super::read_sparse_membership::read_sparse_membership;
use super::layer_finish_due::layer_finish_due;
use super::left_out_returning::left_out_returning;
use super::plan_current_overlay::plan_current_overlay;
use super::refresh_layer::refresh_layer;
use super::return_to_base::return_to_base;
use super::search_before_finish::search_before_finish;
use super::sync_layer_paths::sync_layer_paths;
use super::sync_overlay::sync_overlay;
use super::take_returning::take_returning;
use super::{OverlayError, LAYER_SCOPE_DIGEST_KEY};
use crate::engine::{classify_path, scope_digest};
use crate::{
    files_per_batch_or_cold, now_ms, IndexOptions, SyncResult, INDEXED_AT_COMMIT_KEY,
    INDEXED_DIRTY_PATHS_KEY,
};
use ::repo_state::engine::path_change::PathChange;
use ::repo_state::Vcs;
use ::store::{IndexCompletion, Store, StoreError};

pub fn sync_current_overlay(
    handle: &Store,
    vcs: &dyn Vcs,
    root: &Path,
    paths: Option<&[String]>,
    options: &IndexOptions,
    cancel: Option<&AtomicBool>,
) -> Result<SyncResult, OverlayError> {
    let stamp = options.indexed_at.unwrap_or_else(now_ms);
    let digest = scope_digest(vcs, root);
    if handle.own_metadata(LAYER_SCOPE_DIGEST_KEY).map_err(OverlayError::Store)?.as_ref() != Some(&digest) {
        handle.begin_index_job(stamp).map_err(OverlayError::Store)?;
    }
    if handle.own_completion().map_err(OverlayError::Store)? != IndexCompletion::Complete {
        let base = base_revision(handle)?;
        return sync_overlay(handle, vcs, root, &base, options, &mut |_| {}, cancel, false);
    }
    let membership = read_sparse_membership(vcs, root);
    let (scan, scope, mut changes, left_out, head, checkpoint, candidates, committed) =
        plan_current_overlay(handle, vcs, root, paths, options, &membership)?;
    let begun = Cell::new(false);
    let begin = || -> Result<(), StoreError> {
        if begun.get() {
            return Ok(());
        }
        handle.begin_index_job(stamp)?;
        begun.set(true);
        Ok(())
    };
    let mut returning = take_returning(
        &mut changes,
        &candidates,
        &mut |p| handle.file_by_path(p),
        &mut |p| handle.base_file_hash(p),
        &|p, hash, stat| {
            !committed.contains(p)
                && classify_path(&::source_files::DiskFileSource, root, p, Some(hash), stat, false, true)
                    == PathChange::Unchanged
        },
    )
    .map_err(OverlayError::Store)?;
    returning.extend(
        left_out_returning(
            &left_out,
            &mut |p| Ok(candidates.contains(p) && handle.file_by_path(p)?.is_some()),
            &mut || Some(committed.clone()),
        )
        .map_err(OverlayError::Store)?,
    );
    returning.sort();
    returning.dedup();
    if !returning.is_empty() {
        begin().map_err(OverlayError::Store)?;
        return_to_base(handle, &returning, stamp).map_err(OverlayError::Store)?;
    }
    let sync_options = IndexOptions {
        scan: Some(scan),
        git: None,
        job_step: true,
        step_begin: Some(&begin),
        files_per_batch: files_per_batch_or_cold(options.files_per_batch),
        ..options.clone()
    };
    let (mut result, mut search) = sync_layer_paths(
        vcs,
        &committed,
        root,
        handle,
        &changes,
        &sync_options,
        &scope,
        &mut |_| {},
        cancel,
    )?;
    if layer_finish_due(&result, cancel) {
        let base_changed = returning.into_iter().collect();
        if refresh_layer(
            handle,
            root,
            stamp,
            &base_changed,
            &|p| {
                layer_path_after(
                    vcs,
                    root,
                    &head,
                    p,
                    membership.holds(p),
                    options.files.unwrap_or(&::source_files::DiskFileSource),
                )
            },
            &begin,
            &|| stop_requested(cancel),
        )
        .map_err(OverlayError::Store)?
        {
            result.mark_cancelled();
            return Ok(result);
        }
        search_before_finish(handle, &mut search, false, &mut result.warnings);
        let metadata = [
            (INDEXED_AT_COMMIT_KEY, head.0.as_str()),
            (INDEXED_DIRTY_PATHS_KEY, checkpoint.as_str()),
            (LAYER_SCOPE_DIGEST_KEY, digest.as_str()),
        ];
        finish_current_layer(handle, vcs, root, options, &metadata, begun.get(), stamp)?;
    } else if result.success {
        result.mark_cancelled();
    }
    Ok(result)
}
