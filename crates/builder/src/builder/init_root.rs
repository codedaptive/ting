use std::path::Path;

use super::await_init_under_way::await_init_under_way;
use super::claim_init_root::claim_init_root;
use super::cold_init::cold_init;
use super::hold_key::HoldKey;
use super::init_claim::InitClaim;
use super::own_layer_built::own_layer_built;
use super::root_initialized::root_initialized;
use super::service_shared::ServiceShared;
use super::{InitAnswer, REBUILD_IN_PROGRESS_MESSAGE};
use crate::folder::index_folder;
use crate::registry::own_layer_folder;
use ::shared::git::{canonical_path, default_vcs};
use ::store::location::database_path_in;
use ::store::Store;
use ::watch_sync::WatchSyncError;

pub(super) fn init_root(
    shared: &ServiceShared,
    root: &str,
    folder: Option<&str>,
    request: u64,
) -> Result<InitAnswer, WatchSyncError> {
    let root = canonical_path(Path::new(root));
    let key = HoldKey::of(&root, folder);
    let db = database_path_in(&root, index_folder(key.folder.as_deref()).as_deref());
    let layered = own_layer_folder(&default_vcs(), &root);
    if layered {
        let opening = super::await_layer_open::await_layer_open(shared, &key);
        if own_layer_built(shared, &root, key.folder.as_deref()) {
            return Ok(InitAnswer::AlreadyInitialized { root: key.root });
        }
        opening?;
    }
    if layered || Store::needs_rebuild(&db) {
        if shared.lock().building.contains(&key) {
            return await_init_under_way(shared, &root, key, request);
        }
        let result = super::index_root::index_root(shared, &key.root, key.folder.as_deref(), false, request)?;
        return Ok(InitAnswer::Built { build: (&result).into(), schemaless_rebuilt: false });
    }
    if root_initialized(&root, &key) {
        return Ok(InitAnswer::AlreadyInitialized { root: key.root });
    }
    match claim_init_root(shared, &root, &key) {
        InitClaim::UnderWay => await_init_under_way(shared, &root, key, request),
        InitClaim::RebuildHeld => Err(WatchSyncError::LockUnavailable(REBUILD_IN_PROGRESS_MESSAGE.into())),
        InitClaim::Claimed => cold_init(shared, &root, key, request),
    }
}
