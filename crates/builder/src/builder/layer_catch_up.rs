use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use super::job_time_left::job_time_left;
use super::open_layer_base_held::open_layer_base_held;
use super::service_shared::ServiceShared;
use super::with_base_handles::WithBaseHandles;
use crate::folder::{index_folder, LiveHandle};
use crate::registry::ProjectLayer;
use ::index::overlay::{catch_up_overlay, OverlayError};
use ::index::{IndexOptions, SyncResult};
use ::shared::git::default_vcs;
use ::store::location::database_path_in;
use ::store::Store;
use crate::seed::discard_index_files;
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
) -> Result<(WithBaseHandles<Store>, Option<SyncResult>), WatchSyncError> {
    let db = database_path_in(root, index_folder(folder).as_deref());
    let replaceable = {
        let _live = LiveHandle::open(&db, "a layer catch-up read");
        Store::needs_rebuild(&db) || Store::open_reader(&db).is_ok()
    };
    if replaceable {
        discard_index_files(root, folder).map_err(|error| WatchSyncError::Failed(error.to_string()))?;
    }
    let base = open_layer_base_held(&shared.options.state_dir, Path::new(&layer.base), folder)
        .map_err(|e| classify_store_error(&e))?;
    let left = deadline_ms.map(|at| move || job_time_left(at, shared.options.clock.now_ms()));
    let options = IndexOptions {
        scan: folder.map(|name| project_scan_config_in(root, name)),
        time_left: left.as_ref().map(|f| f as &dyn Fn() -> Duration),
        ..IndexOptions::default()
    };
    catch_up_overlay(&db, base.store, &default_vcs(), root, refresh, &options, &mut |_| {}, cancel)
        .map(|(store, sync)| (WithBaseHandles { store, handles: base.handles }, sync))
        .map_err(|error| {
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
        })
}
