use crate::service::BuilderService;
use std::cell::RefCell;
use std::time::{Duration, Instant};

impl BuilderService {
    /// Waits until the teardown thread of the effective `stop` has done its work, joins it, and returns how many
    /// service threads it joined: 2 (the runner and the poller) when the runner had ended within stop's grace, 1
    /// when stop left the runner running. `None` at once before any effective stop, and `None` when `limit`, a hang
    /// guard only, passes first. Once joined, every later call returns the same count.
    pub fn await_teardown(&self, limit: Duration) -> Option<usize> {
        let deadline = Instant::now() + limit;
        // Held throughout, so concurrent waits join the handle once and later ones read the cached count.
        let mut kept = self.teardown.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(joined) = self.teardown_joined.get() {
            return Some(*joined);
        }
        let mut state = self.shared.lock();
        if !state.stopped {
            return None;
        }
        while self.teardown_done.get().is_none() {
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return None;
            }
            state = self.shared.wait(state, left);
        }
        drop(state);
        let joined = kept.take()?.join().ok()?;
        Some(*self.teardown_joined.get_or_init(|| joined))
    }
}

/// One effective stop's observed bounds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StopGrace {
    /// The grace the caller gave the running job.
    pub grace: Duration,
    /// The timeout passed to the hold teardown wait, at most `HOLD_TEARDOWN`.
    pub teardown_wait: Duration,
}

thread_local! {
    static STOP_GRACES: RefCell<Vec<StopGrace>> = const { RefCell::new(Vec::new()) };
}

/// Records, on this thread, what an effective stop gave: `grace` and the `teardown_wait` it passed on.
pub(crate) fn record_stop_grace(grace: Duration, teardown_wait: Duration) {
    STOP_GRACES.with(|graces| graces.borrow_mut().push(StopGrace { grace, teardown_wait }));
}

/// Takes this thread's recorded stops in the order they were made, clearing them for the next observation.
pub fn take_stop_graces() -> Vec<StopGrace> {
    STOP_GRACES.with(|graces| std::mem::take(&mut *graces.borrow_mut()))
}

impl BuilderService {
    /// Observe job registrations and wakeups while the service runner is active.
    pub fn shared(&self) -> &builder_holds::ServiceShared {
        &self.shared
    }
}
