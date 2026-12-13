use crate::logging::{format_job_line, JobEvent};
use crate::options::BuilderServiceOptions;
use crate::service_state::ServiceState;
use std::sync::{Condvar, Mutex, MutexGuard};
use std::time::Duration;

/// The options, the state behind one lock, and one condition every change of the state is announced on (a job
/// queued or finished, a hold opened or released, a stop), which every waiter rechecks its own condition after.
pub struct ServiceShared {
    pub options: BuilderServiceOptions,
    state: Mutex<ServiceState>,
    changed: Condvar,
}

impl ServiceShared {
    pub fn new(options: BuilderServiceOptions, state: ServiceState) -> ServiceShared {
        ServiceShared { options, state: Mutex::new(state), changed: Condvar::new() }
    }

    /// The state, whatever a panicked holder of the lock left in it.
    pub fn lock(&self) -> MutexGuard<'_, ServiceState> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Releases the lock until the next change or `timeout`, and takes it again.
    pub fn wait<'a>(&self, guard: MutexGuard<'a, ServiceState>, timeout: Duration) -> MutexGuard<'a, ServiceState> {
        self.changed.wait_timeout(guard, timeout).unwrap_or_else(|e| e.into_inner()).0
    }

    /// Announces a change to every waiter.
    pub fn notify(&self) {
        self.changed.notify_all();
    }

    /// One diagnostic line.
    pub fn log(&self, line: &str) {
        (self.options.log)(line);
    }

    /// One `builder.log` line for `event`, stamped by the service's clock.
    pub fn job_line(&self, event: &JobEvent) {
        (self.options.job_log)(&format_job_line(event, self.options.clock.now_ms()));
    }
}
