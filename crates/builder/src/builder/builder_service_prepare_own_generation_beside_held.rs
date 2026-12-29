use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::await_job::await_job;
use super::graph_need::GraphNeed;
use super::hold_key::HoldKey;
use super::layer_graph_wait::layer_graph_wait;
use super::own_generation_job::own_generation_job;
use super::own_generation_opened::OwnGenerationOpened;
use super::BuilderService;
use ::shared::git::default_vcs;
use ::watch_sync::{classify_store_error, WatchSyncError};

impl BuilderService {
    pub fn prepare_own_generation_beside_held(&self, root: &Path, folder: Option<&str>) -> Result<(), WatchSyncError> {
        let shared = &self.shared;
        let key = HoldKey::of(root, folder);
        let (root, folder) = (Path::new(&key.root), key.folder.as_deref());
        let cancel = AtomicBool::new(false);
        loop {
            match layer_graph_wait(shared, &default_vcs(), root, folder) {
                GraphNeed::Unread(message) => return Err(WatchSyncError::Failed(message)),
                GraphNeed::Prepare(target, from_nothing) => {
                    let mut state = shared.lock();
                    let id = state
                        .queue
                        .enqueue_graph(&target, from_nothing, &key.root)
                        .map_err(|error| WatchSyncError::Failed(error.to_string()))?;
                    shared.notify();
                    let (_state, outcome) = await_job(shared, state, &id, &|_| None);
                    outcome?;
                }
                GraphNeed::Ready(_) => {
                    if let OwnGenerationOpened::Opened(store, _) =
                        own_generation_job(shared, root, folder, false, Some(&cancel), None)?
                    {
                        return store.close().map_err(|error| classify_store_error(&error));
                    }
                }
            }
        }
    }
}
