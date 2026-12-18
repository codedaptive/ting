use std::sync::MutexGuard;
use std::time::{Duration, Instant};

use super::client_shared::ClientShared;
use super::client_state::ClientState;

pub(super) fn when_up<'a>(
    shared: &'a ClientShared,
    mut state: MutexGuard<'a, ClientState>,
    wait: Duration,
) -> (MutexGuard<'a, ClientState>, bool) {
    let deadline = Instant::now() + wait;
    loop {
        if state.up {
            return (state, true);
        }
        let now = Instant::now();
        if !state.stopping && state.child.is_none() && state.restart_at.is_none() {
            state.restart_at = Some(now);
            shared.notify();
        }
        if state.stopping || now >= deadline {
            return (state, false);
        }
        state = shared.wait(state, deadline - now);
    }
}
