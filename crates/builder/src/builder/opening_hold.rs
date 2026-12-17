use super::hold::Hold;
use super::hold_key::HoldKey;
use super::service_state::ServiceState;

pub(super) fn opening_hold(state: &mut ServiceState, key: &HoldKey, generation: u64) -> Hold {
    Hold { open: state.open_intents.remove(key), ..Hold::opening(generation) }
}
