use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::base_changed_paths::base_changed_paths;
use super::files_still_to_do::files_still_to_do;
use super::folder_is_sparse::folder_is_sparse;
use super::held_or_recorded::held_or_recorded;
use super::layer_base_commit_key::LAYER_BASE_COMMIT_KEY;
use super::layer_base_from::layer_base_from;
use super::layer_candidates::layer_candidates;
use super::layer_count_changes::layer_count_changes;
use super::layer_path_after::layer_path_after;
use super::overlay_error::OverlayError;
use super::overlay_snapshot::overlay_snapshot;
use super::read_held_paths::read_held_paths;
use super::refresh_layer::refresh_layer;
use super::scope_changes::scope_changes;
use super::{LAYER_SCOPE_DIGEST_KEY, OVERLAY_BUILD_KEY};
use crate::engine::scope_digest;
use crate::{
    files_per_batch_or_cold, now_ms, sync_paths, IndexOptions, IndexProgress, NoSearchSink,
    SyncResult, INDEXED_AT_COMMIT_KEY,
};
use crate::{indexed_dirty_paths, INDEXED_DIRTY_PATHS_KEY};
use ::repo_state::{Revision, Vcs};
use ::source_files::{hash_content, indexed_text, read_bounded_source, ScanSkipStats};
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
    let digest = scope_digest(vcs, folder);
    let holds = |path: &str| folder.join(path).symlink_metadata().is_ok();
    let scan = ::watcher::project_index::project_scan_config(folder, options.scan.as_ref());
    let (changes, head, checkpoint) =
        overlay_snapshot(vcs, folder, base, &holds).map_err(OverlayError::Vcs)?;
    let recorded = indexed_dirty_paths(handle, &base.0)
        .map_err(OverlayError::Store)?
        .unwrap_or_default();
    let held = held_or_recorded(recorded, &read_held_paths(handle, folder), &holds);
    let sparseness = folder_is_sparse(vcs, folder);
    let mut stats = ScanSkipStats::default();
    let scoped =
        scope_changes(handle, folder, &scan, &holds, &mut stats).map_err(OverlayError::Store)?;
    let mut changes = layer_candidates(changes, held, scoped, sparseness, &holds);
    if resume {
        let written = handle.file_hashes().map_err(OverlayError::Store)?.into_iter().collect();
        let disk_hash = |path: &str| {
            let source = read_bounded_source(&folder.join(path)).ok()?;
            let text = indexed_text(path, &source)?;
            Some(hash_content(&text))
        };
        changes.changed = files_still_to_do(&changes.changed, &written, &disk_hash, false);
    }
    let files_per_batch = files_per_batch_or_cold(options.files_per_batch);
    let sync_options = IndexOptions {
        scan: Some(scan),
        git: None,
        job_step: true,
        files_per_batch,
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
    let result = sync_paths(
        folder,
        handle,
        &changes,
        &sync_options,
        None,
        &mut NoSearchSink,
        progress,
        cancel,
    )
    .map_err(OverlayError::Store)?;
    if result.success && !result.cancelled {
        let stamp = options.indexed_at.unwrap_or_else(now_ms);
        refresh_layer(
            handle,
            folder,
            stamp,
            &base_changed,
            &|p| layer_path_after(vcs, folder, base, p),
            &|| Ok(()),
        )
        .map_err(OverlayError::Store)?;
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
    }
    Ok(result)
}
