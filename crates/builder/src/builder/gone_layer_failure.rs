use std::path::Path;

use super::fail_open_in::fail_open_in;
use super::gone_below::gone_below;
use super::hold_key::HoldKey;
use super::hold_phase::HoldPhase;
use super::service_shared::ServiceShared;

pub(super) fn gone_layer_failure(shared: &ServiceShared, key: &HoldKey) -> Option<String> {
    let gone = gone_below(&shared.options.state_dir, Path::new(&key.root))?;
    let message = format!("{gone} is gone");
    let mut state = shared.lock();
    let generation = state
        .holds
        .get(key)
        .filter(|hold| hold.phase == HoldPhase::Opening)
        .map(|hold| hold.generation);
    fail_open_in(&mut state, key, generation, true, &message);
    drop(state);
    shared.notify();
    shared.log(&format!("Could not hold {}: {message}", key.root));
    Some(message)
}
