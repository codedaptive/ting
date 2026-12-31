use std::sync::MutexGuard;
use std::time::{Duration, Instant};

use super::{send, target, ClientShared, ClientState, Request};

pub(super) fn resend_request<'a>(
    shared: &'a ClientShared,
    mut state: MutexGuard<'a, ClientState>,
    request: &mut Request,
    wait: Duration,
) -> MutexGuard<'a, ClientState> {
    if let Some((generation, stdin)) = target(&state).filter(|(generation, _)| *generation != request.generation) {
        drop(state);
        send(shared, stdin, &request.line);
        request.generation = generation;
        return shared.lock();
    }
    if !state.stopping && state.child.is_none() && state.restart_at.is_none() {
        state.restart_at = Some(Instant::now());
        shared.notify();
    }
    shared.wait(state, wait)
}
