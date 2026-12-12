use std::sync::{Condvar, Mutex, MutexGuard};
use std::time::Duration;

use super::send_queue_places::send_queue_places;
use super::service_state::ServiceState;
use super::{format_job_line, BuilderServiceOptions, JobEvent};

pub(super) struct ServiceShared {
    pub(super) options: BuilderServiceOptions,
    pub(super) state: Mutex<ServiceState>,
    place_sends: Mutex<()>,
    pub(super) changed: Condvar,
}

impl ServiceShared {
    pub(super) fn new(options: BuilderServiceOptions, state: ServiceState) -> ServiceShared {
        ServiceShared { options, state: Mutex::new(state), place_sends: Mutex::new(()), changed: Condvar::new() }
    }

    pub(super) fn send_places_after_unlock(&self, state: MutexGuard<'_, ServiceState>, due: Vec<(u64, u32)>) {
        let _sending = self.place_sends.lock().unwrap_or_else(|e| e.into_inner());
        drop(state);
        send_queue_places(self, due);
    }

    /// The state, whatever a panicked holder of the lock left in it.
    pub(super) fn lock(&self) -> MutexGuard<'_, ServiceState> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Releases the lock until the next change or `timeout`, and takes it again.
    pub(super) fn wait<'a>(&self, guard: MutexGuard<'a, ServiceState>, timeout: Duration) -> MutexGuard<'a, ServiceState> {
        self.changed.wait_timeout(guard, timeout).unwrap_or_else(|e| e.into_inner()).0
    }

    /// Announces a change to every waiter.
    pub(super) fn notify(&self) {
        self.changed.notify_all();
    }

    /// One diagnostic line.
    pub(super) fn log(&self, line: &str) {
        (self.options.log)(line);
    }

    /// One `builder.log` line for `event`, stamped by the service's clock.
    pub(super) fn job_line(&self, event: &JobEvent) {
        (self.options.job_log)(&format_job_line(event, self.options.clock.now_ms()));
    }
}
