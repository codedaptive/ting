//! `sync_overlay`: sync an overlay's changed and rescoped files into it and finish its job, clearing its build mark
//! and recording its commit and its scope digest, with the not-indexed counts written, removed or left as they were
//! by what `folder_is_sparse` says of its folder (`layer_count_changes`).
//!
//! Proven by the tests `zit_overlay_build_writes_only_the_changed_files` and
//! `zit_overlay_build_stopped_partway_is_finished_by_finish_overlay` (crates/tessera/tests/sync/overlay_engine.rs), and
//! `zit_scope_layer_edit_rebuilds_the_merged_view` and `zit_scope_layer_empty_digest_rebuilds_once`
//! (crates/tessera/tests/sync/layer_scope_catch_up.rs), and `zit_full_tree_layer_rebuild_writes_split_counts` and
//! `zit_layer_walked_full_then_sparse_drops_its_counts_and_reads_the_base`
//! (crates/tessera/tests/sync/layer_not_indexed_counts.rs), and
//! `zit_catch_up_overlay_cancel_keeps_marks_until_completed` (crates/tessera/tests/sync/overlay_wire.rs); its
//! resolution on the handle by `zit_overlay_plus_base_equals_one_index_synced_with_the_same_changes`
//! (crates/tessera/tests/sync/overlay_wire.rs).

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::folder_is_sparse::folder_is_sparse;
use super::layer_count_changes::layer_count_changes;
use super::overlay_changes::overlay_changes;
use super::overlay_error::OverlayError;
use super::scope_changes::scope_changes;
use super::{LAYER_SCOPE_DIGEST_KEY, OVERLAY_BUILD_KEY};
use crate::engine::scope_digest;
use crate::{now_ms, sync_paths, IndexOptions, COLD_BUILD_FILES_PER_BATCH, IndexProgress, NoSearchSink, SyncResult, INDEXED_AT_COMMIT_KEY};
use ::repo_state::{Revision, Vcs};
use ::source_files::ScanSkipStats;
use ::store::{Store, StoreBatch};
use ::watcher::ChangeSet;

pub(super) fn sync_overlay(
    handle: &Store,
    vcs: &dyn Vcs,
    folder: &Path,
    base: &Revision,
    options: &IndexOptions,
    progress: &mut dyn FnMut(&IndexProgress),
    cancel: Option<&AtomicBool>,
) -> Result<SyncResult, OverlayError> {
    let digest = scope_digest(vcs, folder);
    let head = vcs.revision(folder).map_err(OverlayError::Vcs)?;
    let holds = |path: &str| folder.join(path).symlink_metadata().is_ok();
    let scan = ::watcher::project_index::project_scan_config(folder, options.scan.as_ref());
    let changes = overlay_changes(vcs, folder, base, &holds).map_err(OverlayError::Vcs)?;
    let sparseness = folder_is_sparse(vcs, folder);
    let mut stats = ScanSkipStats::default();
    let changes = ChangeSet {
        changed: changes
            .changed
            .iter()
            .chain(&scope_changes(handle, folder, &scan, &holds, &mut stats).map_err(OverlayError::Store)?)
            .cloned()
            .collect::<BTreeSet<String>>()
            .into_iter()
            .collect(),
        ..changes
    };
    let files_per_batch = match options.files_per_batch {
        0 => COLD_BUILD_FILES_PER_BATCH,
        explicit => explicit,
    };
    let sync_options = IndexOptions { scan: Some(scan), git: None, job_step: true, files_per_batch, ..options.clone() };
    let result = sync_paths(folder, handle, &changes, &sync_options, None, &mut NoSearchSink, progress, cancel)
        .map_err(OverlayError::Store)?;
    if result.success && !result.cancelled {
        let (counts, removed) = layer_count_changes(sparseness, &stats);
        let mut metadata = vec![
            (OVERLAY_BUILD_KEY, ""),
            (INDEXED_AT_COMMIT_KEY, head.0.as_str()),
            (LAYER_SCOPE_DIGEST_KEY, digest.as_str()),
        ];
        metadata.extend(counts.iter().map(|(key, value)| (*key, value.as_str())));
        handle
            .finish_index_job_removing(
                &StoreBatch::default(),
                &metadata,
                removed,
                options.indexed_at.unwrap_or_else(now_ms),
            )
            .map_err(OverlayError::Store)?;
    }
    Ok(result)
}
