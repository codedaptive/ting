use super::hold_key::HoldKey;
use super::service_state::ServiceState;

pub(super) fn leave_building(state: &mut ServiceState, key: &HoldKey) {
    state.building.remove(key);
    state.open_intents.remove(key);
}
