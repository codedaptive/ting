use std::cell::Cell;
use std::path::Path;

use super::overlay_snapshot::overlay_snapshot;
use crate::{indexed_dirty_paths, INDEXED_DIRTY_PATHS_KEY};
use super::{OverlayError, LAYER_SCOPE_DIGEST_KEY};
use crate::{now_ms, sync_paths, IndexOptions, NoSearchSink, SyncResult, INDEXED_AT_COMMIT_KEY};
use ::repo_state::{Revision, Vcs};
use ::store::{Store, StoreBatch, StoreError};
use ::watcher::project_index::project_scan_config;

pub fn sync_current_overlay(
    handle: &Store,
    vcs: &dyn Vcs,
    root: &Path,
    options: &IndexOptions,
) -> Result<SyncResult, OverlayError> {
    let recorded = |key| handle.metadata(key).map_err(OverlayError::Store)?.ok_or(OverlayError::NoRevision);
    let from = Revision(recorded(INDEXED_AT_COMMIT_KEY)?);
    let digest = recorded(LAYER_SCOPE_DIGEST_KEY)?;
    let previous = indexed_dirty_paths(handle, &from.0).map_err(OverlayError::Store)?.unwrap_or_default();
    let (mut changes, head, checkpoint) = overlay_snapshot(vcs, root, &from, &|path| root.join(path).symlink_metadata().is_ok())
        .map_err(OverlayError::Vcs)?;
    changes.changed.extend(previous);
    let stamp = options.indexed_at.unwrap_or_else(now_ms);
    let begun = Cell::new(false);
    let begin = || -> Result<(), StoreError> {
        handle.begin_index_job(stamp)?;
        begun.set(true);
        Ok(())
    };
    let sync_options = IndexOptions {
        scan: Some(project_scan_config(root, options.scan.as_ref())),
        git: None,
        job_step: true,
        step_begin: Some(&begin),
        ..options.clone()
    };
    let result = sync_paths(root, handle, &changes, &sync_options, None, &mut NoSearchSink, &mut |_| {}, None)
        .map_err(OverlayError::Store)?;
    if result.success && !result.cancelled {
        let metadata = [
            (INDEXED_AT_COMMIT_KEY, head.0.as_str()),
            (INDEXED_DIRTY_PATHS_KEY, checkpoint.as_str()),
            (LAYER_SCOPE_DIGEST_KEY, digest.as_str()),
        ];
        if begun.get() {
            handle.finish_index_job_removing(&StoreBatch::default(), &metadata, &[], stamp)
                .map_err(OverlayError::Store)?;
        } else if head != from || recorded(INDEXED_DIRTY_PATHS_KEY)? != checkpoint {
            handle.write_batch_with_metadata(&StoreBatch::default(), &metadata, stamp).map_err(OverlayError::Store)?;
        }
    }
    Ok(result)
}
