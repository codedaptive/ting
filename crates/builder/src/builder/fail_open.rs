use super::fail_open_in::fail_open_in;
use super::hold_key::HoldKey;
use super::service_shared::ServiceShared;
use ::watch_sync::WatchSyncError;

pub(super) fn fail_open(
    shared: &ServiceShared,
    key: &HoldKey,
    generation: u64,
    overlay: bool,
    message: String,
) -> Result<(), WatchSyncError> {
    let mut state = shared.lock();
    fail_open_in(&mut state, key, Some(generation), overlay, &message);
    drop(state);
    shared.notify();
    shared.log(&format!("Could not hold {}: {message}", key.root));
    Err(WatchSyncError::Failed(message))
}
