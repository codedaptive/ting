use super::hold_key::HoldKey;
use super::service_state::ServiceState;

pub(super) fn leave_building(state: &mut ServiceState, key: &HoldKey) {
    state.building.remove(key);
    if !state.open_intents.remove(key) {
        return;
    }
    if let Some(hold) = state.holds.get_mut(key).filter(|hold| !hold.closed) {
        hold.open = true;
    }
}
