use std::sync::{Arc, Condvar, Mutex, TryLockError};
use std::time::Duration;

use super::service_state::ServiceState;
use super::state_guard::StateGuard;
use super::status_view::StatusView;
use super::{format_job_line, BuilderServiceOptions, JobEvent};

pub(super) struct ServiceShared {
    pub(super) options: BuilderServiceOptions,
    pub(super) state: Mutex<ServiceState>,
    status: Mutex<Arc<StatusView>>,
    pub(super) place_sends: Mutex<()>,
    pub(super) changed: Condvar,
}

impl ServiceShared {
    pub(super) fn new(options: BuilderServiceOptions, state: ServiceState) -> ServiceShared {
        ServiceShared {
            options,
            status: Mutex::new(Arc::new(StatusView::new(&state))),
            state: Mutex::new(state),
            place_sends: Mutex::new(()),
            changed: Condvar::new(),
        }
    }

    pub(super) fn lock(&self) -> StateGuard<'_> {
        StateGuard::new(self, self.state.lock().unwrap_or_else(|e| e.into_inner()))
    }

    pub(super) fn try_lock_state(&self) -> Option<StateGuard<'_>> {
        let guard = match self.state.try_lock() {
            Ok(guard) => guard,
            Err(TryLockError::WouldBlock) => return None,
            Err(TryLockError::Poisoned(e)) => e.into_inner(),
        };
        Some(StateGuard::new(self, guard))
    }

    pub(super) fn wait<'a>(&self, mut guard: StateGuard<'a>, timeout: Duration) -> StateGuard<'a> {
        guard.with_unlocked(|inner| self.changed.wait_timeout(inner, timeout).unwrap_or_else(|e| e.into_inner()));
        guard
    }

    pub(super) fn wait_for_change<'a>(&self, mut guard: StateGuard<'a>) -> StateGuard<'a> {
        guard.with_unlocked(|inner| (self.changed.wait(inner).unwrap_or_else(|e| e.into_inner()), ()));
        guard
    }

    pub(super) fn publish_status(&self, state: &ServiceState) {
        let mut next = Arc::new(StatusView::new(state));
        std::mem::swap(&mut *self.status.lock().unwrap_or_else(|e| e.into_inner()), &mut next);
    }

    pub(super) fn status_view(&self) -> Arc<StatusView> {
        self.status.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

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
