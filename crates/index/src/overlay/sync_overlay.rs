use std::collections::BTreeSet;
use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::base_changed_paths::base_changed_paths;
use super::disk_content_hash::disk_content_hash;
use super::files_still_to_do::files_still_to_do;
use super::folder_is_sparse::folder_is_sparse;
use super::held_or_recorded::held_or_recorded;
use super::layer_base_commit_key::LAYER_BASE_COMMIT_KEY;
use super::layer_base_from::layer_base_from;
use super::layer_candidates::layer_candidates;
use super::layer_count_changes::layer_count_changes;
use super::layer_finish_due::layer_finish_due;
use super::layer_path_after::layer_path_after;
use super::layer_resolve_batch::layer_resolve_batch;
use super::overlay_error::OverlayError;
use super::overlay_snapshot::overlay_snapshot;
use super::read_held_paths::read_held_paths;
use super::refresh_layer::refresh_layer;
use super::return_to_base::return_to_base;
use super::run_beside::run_beside;
use super::scope_changes::scope_changes;
use super::take_returning::take_returning;
use super::{LAYER_SCOPE_DIGEST_KEY, OVERLAY_BUILD_KEY};
use crate::engine::{classify_path, scope_digest, stopped_result};
use ::repo_state::engine::path_change::PathChange;
use crate::{
    files_per_batch_or_cold, now_ms, sync_paths, IndexOptions, IndexProgress, NoSearchSink,
    SyncResult, INDEXED_AT_COMMIT_KEY,
};
use crate::{indexed_dirty_paths, INDEXED_DIRTY_PATHS_KEY};
use ::repo_state::{Revision, Vcs};
use ::shared::stop_requested;
use ::source_files::{build_scope_ignore, scan_directory_with_options, ScanSkipStats};
use ::store::{Store, StoreBatch};

#[allow(clippy::too_many_arguments)]
pub(super) fn sync_overlay(
    handle: &Store,
    vcs: &dyn Vcs,
    folder: &Path,
    base: &Revision,
    options: &IndexOptions,
    progress: &mut dyn FnMut(&IndexProgress),
    cancel: Option<&AtomicBool>,
    resume: bool,
) -> Result<SyncResult, OverlayError> {
    if let Some(stopped) = stopped_result(cancel) {
        return Ok(stopped);
    }
    let digest = scope_digest(vcs, folder);
    let holds = |path: &str| folder.join(path).symlink_metadata().is_ok();
    let scan = ::watcher::project_index::project_scan_config(folder, options.scan.as_ref());
    let ((walked, stats), (scope, snapshot)) = run_beside(
        || {
            let mut stats = ScanSkipStats::default();
            let walked: BTreeSet<String> =
                scan_directory_with_options(folder, &scan, None, Some(&mut stats)).into_iter().collect();
            (walked, stats)
        },
        || run_beside(|| build_scope_ignore(folder, &scan, None), || overlay_snapshot(vcs, folder, base, &holds)),
    );
    if let Some(stopped) = stopped_result(cancel) {
        return Ok(stopped);
    }
    let (changes, head, checkpoint) = snapshot.map_err(OverlayError::Vcs)?;
    let recorded = indexed_dirty_paths(handle, &base.0)
        .map_err(OverlayError::Store)?
        .unwrap_or_default();
    let held_paths = read_held_paths(handle, folder);
    let held = held_or_recorded(recorded, &held_paths, &holds);
    let sparseness = folder_is_sparse(vcs, folder);
    let scoped = scope_changes(handle, &walked, &holds).map_err(OverlayError::Store)?;
    if let Some(stopped) = stopped_result(cancel) {
        return Ok(stopped);
    }
    let mut changes = layer_candidates(changes, held, scoped, sparseness, &holds);
    let stamp = options.indexed_at.unwrap_or_else(now_ms);
    let returning = take_returning(
        &mut changes,
        &held_paths,
        &mut |p| handle.file_by_path(p),
        &mut |p| handle.base_file_hash(p),
        &|p, hash, stat| {
            classify_path(folder, p, Some(hash), stat, false, true) == PathChange::Unchanged
        },
    )
    .map_err(OverlayError::Store)?;
    if !returning.is_empty() {
        if let Some(stopped) =
            return_to_base(handle, &returning, stamp, cancel).map_err(OverlayError::Store)?
        {
            return Ok(stopped);
        }
    }
    if resume {
        let written = handle.file_hashes().map_err(OverlayError::Store)?.into_iter().collect();
        let disk_hash = |path: &str| disk_content_hash(folder, path);
        changes.changed = files_still_to_do(&changes.changed, &written, &disk_hash, false);
    }
    if let Some(stopped) = stopped_result(cancel) {
        return Ok(stopped);
    }
    let files_per_batch = files_per_batch_or_cold(options.files_per_batch);
    let sync_options = IndexOptions {
        scan: Some(scan),
        git: None,
        job_step: true,
        files_per_batch,
        resolve_batch: layer_resolve_batch(options.resolve_batch),
        ..options.clone()
    };
    let base_changed = base_changed_paths(
        vcs,
        folder,
        layer_base_from(
            handle
                .own_metadata(LAYER_BASE_COMMIT_KEY)
                .map_err(OverlayError::Store)?,
            handle
                .own_metadata(INDEXED_AT_COMMIT_KEY)
                .map_err(OverlayError::Store)?,
        )
        .as_deref(),
        base,
    )
    .map_err(OverlayError::Vcs)?;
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
        let base_changed: BTreeSet<String> = base_changed.into_iter().chain(returning).collect();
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
        let (counts, removed) = layer_count_changes(sparseness, &stats);
        let mut metadata = vec![
            (OVERLAY_BUILD_KEY, ""),
            (LAYER_BASE_COMMIT_KEY, base.0.as_str()),
            (INDEXED_AT_COMMIT_KEY, head.0.as_str()),
            (INDEXED_DIRTY_PATHS_KEY, checkpoint.as_str()),
            (LAYER_SCOPE_DIGEST_KEY, digest.as_str()),
        ];
        metadata.extend(counts.iter().map(|(key, value)| (*key, value.as_str())));
        handle
            .finish_index_job_removing(&StoreBatch::default(), &metadata, removed, stamp)
            .map_err(OverlayError::Store)?;
    } else if result.success {
        result.mark_cancelled();
    }
    Ok(result)
}
