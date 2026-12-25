use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::Duration;

use super::hold_key::HoldKey;
use super::hold_search::{put_back_search, take_hold_search};
use super::job_deadline_at::job_deadline_at;
use super::job_time_left::job_time_left;
use super::layer_catch_up::layer_catch_up;
use super::lock_unavailable::lock_unavailable;
use super::lineage_refusal::lineage_refusal;
use super::service_shared::ServiceShared;
use super::sync_own_edits::sync_own_edits;
use crate::folder::mark_writer_ready_in;
use crate::registry::{own_layer_folder, project_layer_of, ProjectKind};
use crate::JobKind;
use crate::QueuedJob;
use ::index::overlay::{sync_base, sync_current_overlay, OverlayError};
use ::index::project_index::sync_project_with_store;
use ::index::{IndexOptions, SyncResult};
use ::shared::git::default_vcs;
use ::store::schema::{LAYER_KIND_KEY, LAYER_KIND_OVERLAY};
use ::store::{Store, StoreError};
use ::watch_sync::classify_store_error;
use ::watch_sync::WatchSyncError;
use ::watcher::project_index::project_scan_config_in;
use ::watcher::ChangeSet;

pub(super) fn sync_job(
    shared: &ServiceShared,
    job: &QueuedJob,
) -> Result<SyncResult, WatchSyncError> {
    let path = Path::new(&job.root);
    check_lineage(path)?;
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
        return Err(WatchSyncError::NotHeld(format!(
            "{} is not held by the index builder",
            job.root
        )));
    };
    if let Some(busy) = lock_unavailable(path, folder) {
        return Err(busy);
    }
    let layer = project_layer_of(&shared.options.state_dir, path).filter(|layer| layer.kind == ProjectKind::Overlay);
    let deadline_ms = job_deadline_at(&shared.lock().job_clocks, &job.id);
    let flag = shared.lock().cancellations.get(&job.id).cloned();
    let own = own_layer_folder(&default_vcs(), path);
    let result = match layer {
        _ if own => {
            sync_current(shared, path, folder, &store, own, watch_paths(job), deadline_ms, flag.as_deref())?
        }
        Some(layer) => {
            check_lineage(path)?;
            let (handle, synced) = layer_catch_up(
                shared,
                path,
                folder,
                &layer,
                flag.as_deref(),
                deadline_ms,
            )?;
            match synced {
                Some(result) => result,
                None => sync_current(
                    shared, path, folder, &handle, own, watch_paths(job), deadline_ms, flag.as_deref(),
                )?,
            }
        }
        None => index_sync(shared, job, &key, &store, generation)?,
    };
    if shared.lock().cancelled(&job.id) {
        return Ok(result);
    }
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

fn check_lineage(path: &Path) -> Result<(), WatchSyncError> {
    match lineage_refusal(path) {
        Some(over) => Err(WatchSyncError::Failed(over.message())),
        None => Ok(()),
    }
}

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
    let cancel = shared.lock().cancellations.get(&job.id).cloned();
    check_lineage(path)?;
    let synced = if let Some(paths) = watch_paths(job) {
        let changes = ChangeSet { changed: paths.to_vec(), ..ChangeSet::default() };
        sync_project_with_store(path, store, &mut search, &changes, &options, &mut |_| {}, cancel.as_deref())
    } else {
        sync_base(path, store, &mut search, &vcs, &options, &mut |_| {}, cancel.as_deref())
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

fn held_overlay(store: &Store) -> bool {
    match store.metadata(LAYER_KIND_KEY) {
        Ok(kind) => kind.as_deref() == Some(LAYER_KIND_OVERLAY),
        Err(error) => matches!(error, StoreError::StaleLayer { .. }),
    }
}

fn watch_paths(job: &QueuedJob) -> Option<&[String]> {
    (job.kind == JobKind::WatchSync && !job.paths.is_empty()).then_some(job.paths.as_slice())
}

#[allow(clippy::too_many_arguments)]
fn sync_current(
    shared: &ServiceShared,
    path: &Path,
    folder: Option<&str>,
    handle: &Store,
    own: bool,
    paths: Option<&[String]>,
    deadline_ms: Option<u64>,
    cancel: Option<&AtomicBool>,
) -> Result<SyncResult, WatchSyncError> {
    let scan = folder.map(|name| project_scan_config_in(path, name));
    let left = deadline_ms.map(|at| move || job_time_left(at, shared.options.clock.now_ms()));
    let options = IndexOptions {
        scan,
        time_left: left.as_ref().map(|f| f as &dyn Fn() -> Duration),
        ..IndexOptions::default()
    };
    check_lineage(path)?;
    let sync = if own { sync_own_edits } else { sync_current_overlay };
    sync(handle, &default_vcs(), path, paths, &options, cancel).map_err(|error| match error {
        OverlayError::Store(error) => classify_store_error(&error),
        other => WatchSyncError::Failed(format!("could not sync the layer of {}: {other:?}", path.display())),
    })
}
