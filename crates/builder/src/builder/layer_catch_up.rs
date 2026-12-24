use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use super::build_beside::build_beside;
use super::job_time_left::job_time_left;
use super::open_layer_base::open_layer_base;
use super::service_shared::ServiceShared;
use crate::folder::index_folder;
use crate::registry::ProjectLayer;
use crate::seed::discard_index_files;
use ::index::overlay::{catch_up_overlay, OverlayError};
use ::index::{IndexOptions, SyncResult};
use ::shared::git::default_vcs;
use ::store::location::database_path_in;
use ::store::{LayeredStore, OverlayBase, Store};
use ::watch_sync::{classify_store_error, WatchSyncError};
use ::watcher::project_index::project_scan_config_in;

pub(super) fn layer_catch_up(
    shared: &ServiceShared,
    root: &Path,
    folder: Option<&str>,
    layer: &ProjectLayer,
    refresh: bool,
    cancel: Option<&AtomicBool>,
    deadline_ms: Option<u64>,
) -> Result<(Store, Option<SyncResult>), WatchSyncError> {
    let db = database_path_in(root, index_folder(folder).as_deref());
    let rebuild = Store::needs_rebuild(&db);
    if !rebuild && Store::open_reader(&db).is_ok() {
        discard_index_files(root, folder).map_err(|error| WatchSyncError::Failed(error.to_string()))?;
    }
    let open_base = || {
        open_layer_base(&shared.options.state_dir, Path::new(&layer.base), folder).map_err(|e| classify_store_error(&e))
    };
    let base = open_base()?;
    let left = deadline_ms.map(|at| move || job_time_left(at, shared.options.clock.now_ms()));
    let options = IndexOptions {
        scan: folder.map(|name| project_scan_config_in(root, name)),
        time_left: left.as_ref().map(|f| f as &dyn Fn() -> Duration),
        ..IndexOptions::default()
    };
    let vcs = default_vcs();
    let catch_up = |at: &Path, base: Box<dyn OverlayBase>| {
        catch_up_overlay(at, base, &vcs, root, refresh, &options, &mut |_| {}, cancel)
            .map_err(|error| overlay_failure(shared, root, folder, error))
    };
    if !rebuild {
        return catch_up(&db, base);
    }
    let synced = build_beside(
        &db,
        |at| -> Result<Option<SyncResult>, WatchSyncError> {
            let (store, synced) = catch_up(at, base)?;
            store.close().map_err(|e| classify_store_error(&e))?;
            Ok(synced)
        },
        |error| WatchSyncError::Failed(format!("could not rebuild the layer of {} beside it: {error}", root.display())),
    )?;
    let store = LayeredStore::open(&db, open_base()?).map_err(|e| classify_store_error(&e))?.into_store();
    Ok((store, synced))
}

fn overlay_failure(shared: &ServiceShared, root: &Path, folder: Option<&str>, error: OverlayError) -> WatchSyncError {
    let display = root.display();
    match error {
        OverlayError::Store(e) => classify_store_error(&e),
        OverlayError::BaseMoving => {
            let key = super::hold_key::HoldKey::of(root, folder);
            shared.lock().base_moving.insert(key);
            WatchSyncError::Failed(format!("the base of {display} is being written; its overlay is not current yet"))
        }
        OverlayError::NoRevision => {
            WatchSyncError::Failed(format!("the base of {display} records no revision to build its overlay against"))
        }
        OverlayError::Vcs(e) => WatchSyncError::Failed(format!("could not read the changes of {display}: {e}")),
    }
}
