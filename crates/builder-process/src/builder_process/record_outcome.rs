use super::build_ask::BuildAsk;
use super::client_key::client_key;
use super::client_state::ClientState;
use ::builder::EnsureOutcome;

const MAX_BUILDING_ROOTS: usize = 256;

pub(super) fn record_outcome(state: &mut ClientState, outcome: &EnsureOutcome, ask: BuildAsk) {
    if state.stopping {
        return;
    }
    match outcome {
        EnsureOutcome::Ready { root } => {
            let key = client_key(root, ask.folder.as_deref());
            state.building.retain(|(k, _)| k != &key);
            if ask.open {
                state.open_held.insert(key.clone());
            } else if !state.held.contains_key(&key) {
                state.open_held.remove(&key);
            }
            state.held.insert(key, (root.clone(), ask.folder));
        }
        EnsureOutcome::Building { root } => {
            let key = client_key(root, ask.folder.as_deref());
            state.building.retain(|(k, _)| k != &key);
            state.building.push((key, ask));
            if state.building.len() > MAX_BUILDING_ROOTS {
                state.building.remove(0);
            }
        }
        EnsureOutcome::NoIndex { .. } => {}
    }
}
