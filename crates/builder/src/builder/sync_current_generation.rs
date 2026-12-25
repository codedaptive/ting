use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::hold_key::HoldKey;
use super::recorded_required_chain::recorded_required_chain;
use super::request_layer_build::request_layer_build;
use super::service_shared::ServiceShared;
use super::sync_own_generation::sync_own_generation;
use ::index::{IndexOptions, SyncResult};
use ::repo_state::{RequiredChain, Vcs};
use ::store::registry::{GenerationRecord, RegistryState};
use ::watch_sync::{classify_store_error, WatchSyncError};

pub(super) fn sync_current_generation(
    shared: &ServiceShared,
    hold: &HoldKey,
    vcs: &dyn Vcs,
    registry: &RegistryState,
    current: &GenerationRecord,
    options: &IndexOptions,
    cancel: Option<&AtomicBool>,
) -> Result<SyncResult, WatchSyncError> {
    replace_hold(shared, hold);
    let state_dir = shared.options.state_dir.as_path();
    let (root, folder) = (Path::new(&hold.root), hold.folder.as_deref());
    let unread = || {
        WatchSyncError::Failed(format!(
            "could not read the current own layer {} of {}",
            current.file.display(),
            root.display()
        ))
    };
    let chain = recorded_required_chain(state_dir, registry, vcs, root, folder);
    let Some(RequiredChain::Layers { steps, .. }) = chain else {
        return Err(unread());
    };
    let branches = steps.into_iter().filter_map(|step| step.branch);
    let pins: Vec<(String, String)> = current.pins.iter().rev().cloned().zip(branches).collect();
    let (store, synced) =
        sync_own_generation(state_dir, vcs, root, &current.file, &pins, options, cancel)?.ok_or_else(unread)?;
    store.close().map_err(|error| classify_store_error(&error))?;
    Ok(synced)
}

fn replace_hold(shared: &ServiceShared, hold: &HoldKey) {
    let mut state = shared.lock();
    if state.holds.get(hold).is_none_or(|held| held.closed) {
        return;
    }
    let requested = request_layer_build(&mut state, hold);
    drop(state);
    shared.notify();
    if let Err(error) = requested {
        shared.log(&format!("could not queue the open of {}: {error}", hold.root));
    }
}
