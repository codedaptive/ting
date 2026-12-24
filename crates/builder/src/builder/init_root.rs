use std::path::Path;

use super::await_init_under_way::await_init_under_way;
use super::claim_init_root::claim_init_root;
use super::cold_init::cold_init;
use super::gone_layer_failure::gone_layer_failure;
use super::hold_key::HoldKey;
use super::init_claim::InitClaim;
use super::init_from_sibling::init_from_sibling;
use super::root_initialized::root_initialized;
use super::index_needs_rebuild::index_needs_rebuild;
use super::service_shared::ServiceShared;
use super::sibling_init::SiblingInit;
use super::{InitAnswer, REBUILD_IN_PROGRESS_MESSAGE};
use crate::folder::{index_folder, is_absent};
use crate::registry::{project_layer_of, ProjectKind};
use ::shared::git::canonical_path;
use ::store::location::database_path_in;
use ::watch_sync::WatchSyncError;

pub(super) fn init_root(
    shared: &ServiceShared,
    root: &str,
    folder: Option<&str>,
    request: u64,
) -> Result<InitAnswer, WatchSyncError> {
    let root = canonical_path(Path::new(root));
    if is_absent(&root) {
        return Err(WatchSyncError::Failed(format!("{} is gone", root.display())));
    }
    let key = HoldKey::of(&root, folder);
    if let Some(message) = gone_layer_failure(shared, &key) {
        return Err(WatchSyncError::Failed(message));
    }
    let mut try_seed = true;
    loop {
        let db = database_path_in(&root, index_folder(key.folder.as_deref()).as_deref());
        let dir = &shared.options.state_dir;
        let overlay = project_layer_of(dir, &root).is_some_and(|layer| layer.kind == ProjectKind::Overlay);
        if overlay {
            let opening = super::await_layer_open::await_layer_open(shared, &key);
            if !index_needs_rebuild(&db) && super::layer_finished::layer_finished(dir, &root, key.folder.as_deref()) {
                return Ok(InitAnswer::AlreadyInitialized { root: key.root });
            }
            opening?;
        }
        if overlay || index_needs_rebuild(&db) {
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
            InitClaim::UnderWay => return await_init_under_way(shared, &root, key, request),
            InitClaim::RebuildHeld => return Err(WatchSyncError::LockUnavailable(REBUILD_IN_PROGRESS_MESSAGE.into())),
            InitClaim::Claimed => {}
        }
        if !try_seed || db.exists() {
            break;
        }
        match init_from_sibling(shared, &root, &key, request) {
            SiblingInit::NoSource => break,
            SiblingInit::Answered(answer) => return answer,
            SiblingInit::SeedFailed => try_seed = false,
        }
    }
    cold_init(shared, &root, key, request)
}
