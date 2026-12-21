use std::collections::BTreeSet;
use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::apply_sparse_rule::apply_sparse_rule;
use super::base_changed_paths::base_changed_paths;
use super::disk_content_hash::disk_content_hash;
use super::folder_is_sparse::folder_is_sparse;
use super::held_or_recorded::held_or_recorded;
use super::layer_base_commit_key::LAYER_BASE_COMMIT_KEY;
use super::layer_finish_due::layer_finish_due;
use super::layer_path_after::layer_path_after;
use super::overlay_error::OverlayError;
use super::overlay_snapshot::overlay_snapshot;
use super::plan_base_move::plan_base_move;
use super::read_held_paths::read_held_paths;
use super::refresh_layer::refresh_layer;
use super::reopen_held_edges::reopen_held_edges;
use super::return_to_base::return_to_base;
use super::run_beside::run_beside;
use super::{LAYER_SCOPE_DIGEST_KEY, OVERLAY_BUILD_KEY};
use crate::engine::{classify_path, scope_digest, stopped_result};
use crate::{
    files_per_batch_or_cold, indexed_dirty_paths, now_ms, sync_paths, IndexOptions,
    IndexProgress, NoSearchSink, SyncResult, INDEXED_AT_COMMIT_KEY, INDEXED_DIRTY_PATHS_KEY,
};
use ::repo_state::engine::path_change::PathChange;
use ::repo_state::{Revision, Vcs};
use ::shared::stop_requested;
use ::source_files::build_scope_ignore;
use ::store::{Store, StoreBatch};
use ::watcher::project_index::project_scan_config;
use ::watcher::ChangeSet;

#[allow(clippy::too_many_arguments)]
pub(super) fn catch_up_base_moved(
    handle: &Store,
    vcs: &dyn Vcs,
    folder: &Path,
    base: &Revision,
    options: &IndexOptions,
    progress: &mut dyn FnMut(&IndexProgress),
    cancel: Option<&AtomicBool>,
) -> Result<SyncResult, OverlayError> {
    if let Some(stopped) = stopped_result(cancel) {
        return Ok(stopped);
    }
    let stamp = options.indexed_at.unwrap_or_else(now_ms);
    let own_key = |key| handle.own_metadata(key).map_err(OverlayError::Store);
    let recorded_head = own_key(INDEXED_AT_COMMIT_KEY)?;
    let recorded_base = own_key(LAYER_BASE_COMMIT_KEY)?;
    let from = Revision(recorded_head.clone().unwrap_or_default());
    let on_disk = |path: &str| folder.join(path).symlink_metadata().is_ok();
    let scan = project_scan_config(folder, options.scan.as_ref());
    let (scope, snapshot) =
        run_beside(|| build_scope_ignore(folder, &scan, None), || overlay_snapshot(vcs, folder, &from, &on_disk));
    let (snapshot, head, checkpoint) = snapshot.map_err(OverlayError::Vcs)?;
    let previous = indexed_dirty_paths(handle, &from.0)
        .map_err(OverlayError::Store)?
        .unwrap_or_default();
    let held = read_held_paths(handle, folder);
    let gone: BTreeSet<String> = snapshot.removed.iter().cloned().collect();
    let own: BTreeSet<String> = snapshot
        .changed
        .into_iter()
        .chain(snapshot.removed)
        .chain(held_or_recorded(previous, &held, &on_disk))
        .collect();
    let plan = plan_base_move(
        &own,
        &held,
        recorded_base,
        recorded_head,
        &mut |recorded| base_changed_paths(vcs, folder, recorded, base).map_err(OverlayError::Vcs),
        &mut |p| handle.file_by_path(p),
        &mut |p| handle.base_file_hash(p),
        &|p, hash, stat| {
            classify_path(folder, p, Some(hash), stat, false, true) == PathChange::Unchanged
        },
        &|p| disk_content_hash(folder, p),
    )?;
    if !plan.returning.is_empty()
        && return_to_base(handle, &plan.returning, stamp, cancel).map_err(OverlayError::Store)?
    {
        if let Some(stopped) = stopped_result(cancel) {
            return Ok(stopped);
        }
    }
    let still_held: BTreeSet<String> = held
        .into_iter()
        .filter(|p| plan.returning.binary_search(p).is_err())
        .collect();
    let read_again: BTreeSet<String> = plan.reread.iter().cloned().collect();
    let mut stopped = false;
    reopen_held_edges(
        &still_held,
        &read_again,
        &plan.base_changed,
        &mut |path| handle.nodes_by_file(path),
        &mut |ids| handle.edges_out_of(ids, &[]),
        &mut |ids| handle.nodes_by_ids(ids),
        &mut |keys, references| {
            handle
                .replace_edges_by_key_with_references_with_stop(keys, references, cancel)
                .map(|outcome| {
                    stopped |= outcome.stopped;
                    outcome.value
                })
        },
    )
    .map_err(OverlayError::Store)?;
    if stopped {
        if let Some(result) = stopped_result(cancel) {
            return Ok(result);
        }
    }
    let changes = apply_sparse_rule(
        ChangeSet { added: Vec::new(), changed: plan.reread, removed: Vec::new(), full_rescan: false },
        &gone,
        folder_is_sparse(vcs, folder),
        &on_disk,
    );
    let sync_options = IndexOptions {
        scan: Some(scan),
        git: None,
        job_step: true,
        files_per_batch: files_per_batch_or_cold(options.files_per_batch),
        ..options.clone()
    };
    let mut result = sync_paths(
        folder,
        handle,
        &changes,
        &sync_options,
        Some(&scope),
        &mut NoSearchSink,
        progress,
        cancel,
    )
    .map_err(OverlayError::Store)?;
    if layer_finish_due(&result, cancel) {
        let base_changed: BTreeSet<String> =
            plan.base_changed.into_iter().chain(plan.returning).collect();
        if refresh_layer(
            handle,
            folder,
            stamp,
            &base_changed,
            &|p| layer_path_after(vcs, folder, base, p),
            &|| Ok(()),
            &|| stop_requested(cancel),
        )
        .map_err(OverlayError::Store)?
        {
            result.mark_cancelled();
            return Ok(result);
        }
        let digest = scope_digest(vcs, folder);
        let metadata = [
            (OVERLAY_BUILD_KEY, ""),
            (LAYER_BASE_COMMIT_KEY, base.0.as_str()),
            (INDEXED_AT_COMMIT_KEY, head.0.as_str()),
            (INDEXED_DIRTY_PATHS_KEY, checkpoint.as_str()),
            (LAYER_SCOPE_DIGEST_KEY, digest.as_str()),
        ];
        handle
            .finish_index_job_removing(&StoreBatch::default(), &metadata, &[], stamp)
            .map_err(OverlayError::Store)?;
    } else if result.success {
        result.mark_cancelled();
    }
    Ok(result)
}
