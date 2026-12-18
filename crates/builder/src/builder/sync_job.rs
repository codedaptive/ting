//! `sync_job`: the body of a `sync`, `catch-up` or `watch-sync` job.

use std::path::Path;
use std::sync::Arc;

use super::hold_key::HoldKey;
use super::hold_search::{put_back_search, take_hold_search};
use super::layer_catch_up::layer_catch_up;
use super::lock_unavailable::lock_unavailable;
use super::service_shared::ServiceShared;
use crate::folder::mark_writer_ready_in;
use crate::registry::{drop_marker, project_layer_of, ProjectKind};
use crate::JobKind;
use crate::QueuedJob;
use ::index::overlay::sync_base;
use ::index::project_index::sync_project_with_store;
use ::index::{new_index_result, IndexOptions, SyncResult};
use ::shared::git::default_vcs;
use ::store::schema::{LAYER_KIND_KEY, LAYER_KIND_OVERLAY};
use ::store::{Store, StoreError};
use ::watch_sync::classify_store_error;
use ::watch_sync::WatchSyncError;
use ::watcher::project_index::project_scan_config_in;
use ::watcher::ChangeSet;

/// Syncs the held index of the job's root in the job's folder (its `HoldKey`; every lock file and index below is that
/// folder's). Refused when the hold was released or is another process's, and `LockUnavailable` when
/// another process owns the root's writes now. A catch-up that ran marks `writer.pid` ready, as the fork's does.
///
/// A layer root (an overlay layer record, `project_layer_of`) is caught up with `layer_catch_up`, which rebuilds a
/// current overlay for every kind but a catch-up; its sync (or an empty successful result when none ran) is the
/// job's result, and the hold's store and search writer are not used. A held store that is an overlay while the root
/// has no layer record any more (it was unregistered while held) fails the job with nothing written.
///
/// An index root syncs with this job's retained store and search writer, git state on: a `watch-sync` the paths it
/// names (`sync_project_with_store`), every other kind (and a `watch-sync` with no paths) through `sync_base`, which
/// folds in what landed since the recorded commit and the uncommitted paths when it can and syncs the whole tree when
/// it cannot. Before the job's first write it takes the hold's writer, or opens and checks one against the store
/// (`take_hold_search`), so the check sees the content revision the last job left; the shared composition compacts a
/// healthy sidecar delta when due and discards one that fell behind the store. This job returns a healthy writer to its
/// original hold only if that generation remains open (`put_back_search`). Sidecar failures are warnings, never failed
/// syncs; the job logs result warnings and failed-discard diagnostics, since no reply carries them.
pub(super) fn sync_job(
    shared: &ServiceShared,
    job: &QueuedJob,
) -> Result<SyncResult, WatchSyncError> {
    let path = Path::new(&job.root);
    let key = HoldKey::of(path, job.folder.as_deref());
    let folder = key.folder.as_deref();
    let held = {
        let state = shared.lock();
        let hold = state
            .holds
            .get(&key)
            .filter(|hold| !hold.closed && hold.owner);
        hold.and_then(|hold| Some((hold.store.clone()?, hold.generation)))
    };
    let Some((store, generation)) = held else {
        return Err(WatchSyncError::Failed(format!(
            "{} was released by the index builder",
            job.root
        )));
    };
    if let Some(busy) = lock_unavailable(path, folder) {
        return Err(busy);
    }
    let layer = project_layer_of(&shared.options.state_dir, path).filter(|layer| layer.kind == ProjectKind::Overlay);
    let result = match layer {
        Some(_) if drop_marker(&shared.options.state_dir, path).exists() => {
            return Err(WatchSyncError::NotHeld(format!("{} is being replaced by an overlay", job.root)));
        }
        Some(layer) => layer_catch_up(shared, path, folder, &layer, job.kind != JobKind::CatchUp)?
            .1
            .unwrap_or_else(nothing_synced),
        None => index_sync(shared, job, &key, &store, generation)?,
    };
    if job.kind == JobKind::CatchUp {
        if let Err(e) = mark_writer_ready_in(path, folder) {
            shared.log(&format!(
                "could not mark the writer of {} ready: {e}",
                job.root
            ));
        }
        let changed = result.added.len() + result.modified.len() + result.removed.len();
        if changed > 0 {
            shared.log(&format!(
                "Caught up {changed} file(s) changed since last run in {}",
                job.root
            ));
        }
    }
    result
        .warnings
        .iter()
        .for_each(|warning| shared.log(&format!("{}: {warning}", job.root)));
    Ok(result)
}

/// The sync of an index root held as `store` under `generation`, with the hold's search writer: refused when `store`
/// is an overlay (`held_overlay`), else the paths of a `watch-sync` that names some, or `sync_base` of the whole root.
/// A named folder (`key.folder`) syncs with `project_scan_config_in` as its scan, so its walk skips that folder.
fn index_sync(
    shared: &ServiceShared,
    job: &QueuedJob,
    key: &HoldKey,
    store: &Arc<Store>,
    generation: u64,
) -> Result<SyncResult, WatchSyncError> {
    if held_overlay(store) {
        return Err(WatchSyncError::Failed(format!("{} is no longer registered over a base", job.root)));
    }
    let path = Path::new(&job.root);
    let mut search = take_hold_search(shared, key, generation, store);
    let vcs = default_vcs();
    let scan = key.folder.as_deref().map(|name| project_scan_config_in(path, name));
    let options = IndexOptions { git: Some(&vcs), scan, ..IndexOptions::default() };
    let synced = if job.kind == JobKind::WatchSync && !job.paths.is_empty() {
        let changes = ChangeSet { changed: job.paths.clone(), ..ChangeSet::default() };
        sync_project_with_store(path, store, &mut search, &changes, &options, &mut |_| {}, None)
    } else {
        sync_base(path, store, &mut search, &vcs, &options, &mut |_| {}, None)
    };
    match synced {
        Ok(result) => {
            put_back_search(shared, key, generation, search);
            Ok(result)
        }
        Err(error) => {
            error.warnings.iter().for_each(|warning| shared.log(&format!("{}: {warning}", job.root)));
            Err(classify_store_error(&error.error))
        }
    }
}

/// Whether the held `store` is an overlay's write handle: its layer kind reads `LAYER_KIND_OVERLAY`, or its read is
/// refused as a stale layer (only an overlay answers that).
fn held_overlay(store: &Store) -> bool {
    match store.metadata(LAYER_KIND_KEY) {
        Ok(kind) => kind.as_deref() == Some(LAYER_KIND_OVERLAY),
        Err(error) => matches!(error, StoreError::StaleLayer { .. }),
    }
}

/// The successful result of a layer catch-up that found its overlay current and synced nothing.
fn nothing_synced() -> SyncResult {
    let mut extraction = new_index_result(0, 0.0);
    extraction.success = true;
    SyncResult {
        success: true,
        cancelled: false,
        files_checked: 0,
        added: Vec::new(),
        modified: Vec::new(),
        removed: Vec::new(),
        unchanged: 0,
        failed: Vec::new(),
        nodes_removed: 0,
        edges_reattached: 0,
        references_resurrected: 0,
        extraction,
        warnings: Vec::new(),
    }
}
