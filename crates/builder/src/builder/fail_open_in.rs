use super::hold_key::HoldKey;
use super::hold_phase::HoldPhase;
use super::service_state::ServiceState;

pub(super) fn fail_open_in(
    state: &mut ServiceState,
    key: &HoldKey,
    generation: Option<u64>,
    overlay: bool,
    message: &str,
) {
    if let Some(generation) = generation {
        let Some(hold) = state.hold_mut(key, generation) else {
            return;
        };
        hold.phase = HoldPhase::Failed(message.to_owned());
    }
    if overlay {
        state.layer_failures.insert(key.clone(), message.to_owned());
    }
}
