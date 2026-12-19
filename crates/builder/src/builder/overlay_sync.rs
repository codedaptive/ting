use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use super::hold_key::HoldKey;
use super::job_deadline_at::job_deadline_at;
use super::job_time_left::job_time_left;
use super::layer_catch_up::layer_catch_up;
use super::open_layer_base::open_layer_base;
use super::service_shared::ServiceShared;
use super::sync_job::watch_paths;
use crate::folder::index_folder;
use crate::registry::ProjectLayer;
use crate::{JobKind, QueuedJob};
use ::index::overlay::{overlay_is_reusable, sync_current_overlay, OverlayError};
use ::index::{IndexOptions, SyncResult};
use ::shared::git::default_vcs;
use ::store::location::database_path_in;
use ::store::Store;
use ::watch_sync::{classify_store_error, WatchSyncError};
use ::watcher::project_index::project_scan_config_in;

pub(super) fn overlay_sync(
    shared: &ServiceShared,
    job: &QueuedJob,
    key: &HoldKey,
    store: &Arc<Store>,
    generation: u64,
    layer: &ProjectLayer,
) -> Result<SyncResult, WatchSyncError> {
    let path = Path::new(&job.root);
    let folder = key.folder.as_deref();
    let deadline_ms = job_deadline_at(&shared.lock().job_clocks, &job.id);
    let db = database_path_in(path, index_folder(folder).as_deref());
    let syncing = job.kind != JobKind::CatchUp;
    if db.is_file()
        && !Store::needs_rebuild(&db)
        && open_layer_base(&shared.options.state_dir, Path::new(&layer.base), folder)
            .is_ok_and(|base| overlay_is_reusable(store, base.as_ref(), &default_vcs(), path, syncing))
    {
        return sync_current(shared, path, folder, store, watch_paths(job), deadline_ms);
    }

    let flag = shared.lock().cancellations.get(&job.id).cloned();
    let (handle, synced) = layer_catch_up(
        shared,
        path,
        folder,
        layer,
        syncing,
        flag.as_deref(),
        deadline_ms,
    )?;
    let result = match synced {
        Some(result) => result,
        None => sync_current(shared, path, folder, &handle, watch_paths(job), deadline_ms)?,
    };
    let fresh = Arc::new(handle);
    let mut displaced = None;
    {
        let mut state = shared.lock();
        if state.is_live(key, generation) {
            if let Some(hold) = state.hold_mut(key, generation) {
                displaced = hold.store.replace(fresh);
            }
        }
    }
    drop(displaced);
    Ok(result)
}

fn sync_current(
    shared: &ServiceShared,
    path: &Path,
    folder: Option<&str>,
    handle: &Store,
    paths: Option<&[String]>,
    deadline_ms: Option<u64>,
) -> Result<SyncResult, WatchSyncError> {
    let scan = folder.map(|name| project_scan_config_in(path, name));
    let left = deadline_ms.map(|at| move || job_time_left(at, shared.options.clock.now_ms()));
    let options = IndexOptions {
        scan,
        time_left: left.as_ref().map(|f| f as &dyn Fn() -> Duration),
        ..IndexOptions::default()
    };
    sync_current_overlay(handle, &default_vcs(), path, paths, &options).map_err(|error| match error {
        OverlayError::Store(error) => classify_store_error(&error),
        other => WatchSyncError::Failed(format!("could not sync the layer of {}: {other:?}", path.display())),
    })
}
