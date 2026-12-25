use super::hold_key::HoldKey;
use super::hold_phase::HoldPhase;
use super::service_shared::ServiceShared;
use super::settle_owed::settle_owed;
use ::watch_sync::WatchSyncError;

pub(super) fn fail_open(
    shared: &ServiceShared,
    key: &HoldKey,
    generation: u64,
    overlay: bool,
    message: String,
) -> Result<(), WatchSyncError> {
    let mut state = shared.lock();
    if let Some(hold) = state.hold_mut(key, generation) {
        hold.phase = HoldPhase::Failed(message.clone());
        if overlay {
            state.layer_failures.insert(key.clone(), message.clone());
            settle_owed(&mut state, key);
        }
    }
    drop(state);
    shared.notify();
    shared.log(&format!("Could not hold {}: {message}", key.root));
    Err(WatchSyncError::Failed(message))
}
