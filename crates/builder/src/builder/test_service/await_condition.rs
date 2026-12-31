use std::sync::Condvar;
use std::time::{Duration, Instant};

use super::wait_guard::WaitGuard;

pub(super) fn await_condition<G: WaitGuard>(
    changed: &Condvar,
    mut guard: G,
    done: impl Fn(&G::Target) -> bool,
    limit: Duration,
) -> bool {
    let deadline = Instant::now() + limit;
    loop {
        if done(&guard) {
            return true;
        }
        let now = Instant::now();
        if now >= deadline {
            return false;
        }
        guard = guard.wait(changed, deadline - now);
    }
}
