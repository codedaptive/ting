use super::hold_key::HoldKey;
use super::request_layer_build::request_layer_build;
use super::service_shared::ServiceShared;
use super::state_guard::StateGuard;

pub(super) fn queue_unheld_open(
    shared: &ServiceShared,
    mut state: StateGuard<'_>,
    key: &HoldKey,
    reason: &str,
) {
    let result = request_layer_build(&mut state, key);
    drop(state);
    shared.notify();
    let root = &key.root;
    shared.log(&match result {
        Ok(()) => format!("queued the layer build of {root}{reason}"),
        Err(error) => format!("could not queue the open of {root}: {error}"),
    });
}
