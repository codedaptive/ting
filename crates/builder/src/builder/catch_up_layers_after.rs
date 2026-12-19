use std::path::Path;

use super::hold_key::HoldKey;
use super::layers_to_catch_up::layers_to_catch_up;
use super::open_layer_base::open_layer_base;
use super::queue_catch_up::queue_catch_up;
use super::read_layer_currency_in::read_layer_currency_in;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use super::sync_hold::SyncHold;
use crate::registry::list_project_layers;
use crate::QueuedJob;
use ::index::overlay::OverlayCurrency;

fn held(state: &ServiceState, key: &HoldKey) -> bool {
    !state.stopping && matches!(SyncHold::of(state.holds.get(key), state.stopping), SyncHold::Sync { .. })
}

pub(super) fn catch_up_layers_after(shared: &ServiceShared, job: &QueuedJob) {
    let base = HoldKey::of(Path::new(&job.root), job.folder.as_deref());
    let layers = list_project_layers(&shared.options.state_dir);
    let pin = open_layer_base(&shared.options.state_dir, Path::new(&job.root), job.folder.as_deref())
        .ok()
        .and_then(|base| ::index::overlay::base_claim(base.as_ref()).ok())
        .map(|claim| claim.pin);
    let failed = |key: &HoldKey| {
        pin.is_some() && shared.lock().holds.get(key).is_some_and(|hold| hold.catch_up_failed_over == pin)
    };
    let stale = |key: &HoldKey| {
        matches!(
            read_layer_currency_in(&shared.options.state_dir, Path::new(&key.root), key.folder.as_deref()),
            Ok(Some(currency)) if currency != OverlayCurrency::Current
        )
    };
    let mut queued = false;
    layers_to_catch_up(&base, &layers, |key| held(&shared.lock(), key), failed, stale, |key| {
        let mut state = shared.lock();
        if !held(&state, key) {
            return;
        }
        match queue_catch_up(&mut state, key) {
            Ok(_) => {
                if let Some(hold) = state.holds.get_mut(key) {
                    hold.catch_up_over = pin;
                }
                queued = true;
            }
            Err(error) => {
                drop(state);
                shared.log(&format!("could not queue the catch-up of {}: {error:?}", key.root));
            }
        }
    });
    if queued {
        shared.notify();
    }
}
