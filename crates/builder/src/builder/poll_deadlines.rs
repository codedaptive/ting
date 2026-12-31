use super::deadline_tick::deadline_tick;
use super::service_shared::ServiceShared;
use super::JobEvent;

pub(super) fn poll_deadlines(shared: &ServiceShared) {
    let mut guard = shared.lock();
    let state = &mut *guard;
    let Some((id, message, fail_job)) = deadline_tick(
        &mut state.job_clocks,
        &state.cancellations,
        &state.workers,
        &mut state.deadline_exit,
        shared.options.clock.now_ms(),
        shared.options.timing.deadline_grace,
        &*shared.options.fault_log,
    ) else {
        return;
    };
    let clock = &state.job_clocks[&id];
    let kind = clock.kind;
    let root = clock.root.clone();
    let failure = fail_job.and_then(|error| {
        let failure = state.queue.fail(&id, &error).err();
        shared.notify();
        failure
    });
    drop(guard);
    shared.job_line(&JobEvent::Fault { kind, root, message: message.clone() });
    shared.log(&message);
    if let Some(error) = failure {
        shared.log(&format!("builder queue: {error}"));
    }
}
