use std::sync::Arc;
use std::time::Instant;

use super::poll_tick::poll_tick;
use super::service_shared::ServiceShared;
use super::{BuilderPush, BuilderToServer};

pub(super) fn poll_holds(shared: Arc<ServiceShared>) {
    let poll = shared.options.timing.poll;
    loop {
        super::refresh_registry_watches::refresh_registry_watches(&shared);
        super::poll_deadlines::poll_deadlines(&shared);
        let now = Instant::now();
        for (state, folder) in poll_tick(&shared, now) {
            (shared.options.send)(&BuilderToServer::Push(BuilderPush::Freshness { state, folder }));
        }
        let next_tick = now + poll;
        let mut state = shared.lock();
        while !state.stopping && Instant::now() < next_tick {
            state = shared.wait(state, next_tick.saturating_duration_since(Instant::now()));
        }
        if state.stopping {
            return;
        }
    }
}
