//! `sync_overlay`: sync an overlay's changed and rescoped files into it and finish its job, clearing its build mark
//! and recording its commit and its scope digest, with the not-indexed counts written, removed or left as they were
//! by what `folder_is_sparse` says of its folder (`layer_count_changes`).

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::atomic::AtomicBool;

use crate::folder_is_sparse::folder_is_sparse;
use crate::layer_count_changes::layer_count_changes;
use crate::overlay_changes::overlay_changes;
use crate::overlay_error::OverlayError;
use crate::scope_changes::scope_changes;
use crate::overlay_build_key::{LAYER_SCOPE_DIGEST_KEY, OVERLAY_BUILD_KEY};
use index_git::scope_digest;
use index_time::epoch_ms;
use index_types::{IndexOptions};
use index_data::IndexProgress;
use index_engine::sync_paths;
use index_search::NoSearchSink;
use index_sync::SyncResult;
use graph_data::status::INDEXED_AT_COMMIT_KEY;
use ccvcslib::{Revision, Vcs};
use ::source_data::ScanSkipStats;
use store_handle::Store;
use graph_data::StoreBatch;
use watcher_bursts::ChangeSet;

/// Syncs into `handle`, the overlay write handle, only the paths `overlay_changes` names for the working copy at
/// `folder` relative to `base` (the base's commit), together with the paths whose scope differs from the merged view
/// (`scope_changes`, spec rule 11): edits, adds and paths brought into scope become overlay rows; deletes and paths put
/// out of scope become tombstones (the handle's file delete). Only when the sync succeeded and was not cancelled does
/// it finish the overlay's job (`Store::finish_index_job_removing` on the handle: the overlay's write count raised and
/// its incomplete mark cleared, server spec rules 52 and 56), clearing `OVERLAY_BUILD_KEY` and recording
/// `INDEXED_AT_COMMIT_KEY` as the layer's own commit (the revision checked out at `folder`) and
/// `LAYER_SCOPE_DIGEST_KEY` as its scope digest, in that one last write, stamped `options.indexed_at` or the clock;
/// otherwise both marks stay and the build is finished later.
///
/// The same last write settles the layer's not-indexed counts by `folder_is_sparse`'s answer, through
/// `layer_count_changes` (server spec rule 46): when the folder holds the whole tree, `scope_changes`' walk is a
/// whole-tree walk, its three counts are written and the retired ignored-path count is removed; when it is sparse,
/// all of the layer's own count rows are removed and the merged read answers the base's; when version control cannot
/// tell, they are left as they were.
///
/// The scope digest (`scope_digest` of `folder`) is read first, before the commit and before the scan config is
/// loaded, so a scope file edited during the build leaves a digest that no longer matches and the next catch-up
/// rebuilds. The commit is read before the change set: `overlay_changes` reads it again, so if HEAD moves between the
/// two reads the recorded commit is the older one, and a layer above diffs from an older commit and takes in more
/// paths than it needs, never fewer.
///
/// The sync runs with the project's scan config (`project_scan_config` of `folder`, or `options.scan` when set), as
/// the base's syncs do, and `scope_changes` walks under the same config; with resolution as the caller's
/// `options.resolve` says, which on the handle resolves against the merged view (base plus overlay), so the changed
/// files' references become edges or unresolved references as a full index of the same tree makes them; with git off,
/// since this function writes the layer's commit itself; as a job step (`job_step`), since `build_overlay` begins the
/// job and this function finishes it; and with no search sink, since the sidecar opens beside the store path and would
/// sit beside the overlay file.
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
    let scan = ::watcher_scope::project_index::project_scan_config(folder, options.scan.as_ref());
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
    let sync_options = IndexOptions { scan: Some(scan), git: None, job_step: true, ..options.clone() };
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
                options.indexed_at.unwrap_or_else(|| epoch_ms(std::time::SystemTime::now())),
            )
            .map_err(OverlayError::Store)?;
    }
    Ok(result)
}
