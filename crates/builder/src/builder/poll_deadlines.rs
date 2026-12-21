use super::deadline_tick::deadline_tick;
use super::service_shared::ServiceShared;
use super::JobEvent;

pub(super) fn poll_deadlines(shared: &ServiceShared) {
    let mut guard = shared.lock();
    let state = &mut *guard;
    let fault = deadline_tick(
        &mut state.job_clocks,
        &state.cancellations,
        &state.workers,
        shared.options.clock.now_ms(),
        shared.options.timing.deadline_grace,
        &*shared.options.fault_log,
    );
    drop(guard);
    if let Some((kind, root, message)) = fault {
        shared.job_line(&JobEvent::Fault { kind, root, message: message.clone() });
        shared.log(&message);
    }
}
