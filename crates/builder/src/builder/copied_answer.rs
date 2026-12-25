use std::path::Path;
use std::time::Instant;
use super::caught_up::caught_up;
use super::hold_result::HoldResult;
use super::hold_key::HoldKey;
use super::hold_root::hold_root;
use super::seeded_build_answer::seeded_build_answer;
use super::service_shared::ServiceShared;
use super::InitAnswer;
use crate::folder::{index_folder, LiveHandle};
use ::store::location::database_path_in;
use ::store::Store;
use ::watch_sync::WatchSyncError;
use super::check_catch_up::check_catch_up;

pub(super) fn copied_answer(shared: &ServiceShared, root: &Path, key: &HoldKey, started: Instant) -> Result<InitAnswer, WatchSyncError> {
    let folder = key.folder.as_deref();
    match hold_root(shared, root, folder) {
        HoldResult::Failed(message) => return Err(WatchSyncError::Failed(message)),
        HoldResult::Rebuilding => {
            return Err(WatchSyncError::Failed(format!("{} is being rebuilt by another process", key.root)));
        }
        HoldResult::Held | HoldResult::Opening => {}
    }
    caught_up(shared, &key.root, folder);
    check_catch_up(shared.lock().holds.get(key), &key.root)?;
    let database = database_path_in(root, index_folder(folder).as_deref());
    let _live = LiveHandle::open(&database, "an init's count read");
    let counts = Store::open_reader(&database)
        .and_then(|store| store.counts())
        .map_err(|e| WatchSyncError::Failed(format!("could not read the copied index of {}: {e}", key.root)))?;
    Ok(InitAnswer::Built {
        build: seeded_build_answer(&counts, started.elapsed().as_secs_f64() * 1000.0),
        schemaless_rebuilt: false,
    })
}
