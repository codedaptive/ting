use super::check_deadlines::check_deadlines;
use super::kind_name::kind_name;
use super::service_shared::ServiceShared;
use super::JobEvent;
use watch_sync::WatchSyncError;

pub(super) fn deadline_tick(shared: &ServiceShared) {
    let grace = shared.options.timing.deadline_grace;
    let mut guard = shared.lock();
    let state = &mut *guard;
    if state.deadline_exit.is_some() {
        return;
    }
    let Some(id) = check_deadlines(
        &mut state.job_clocks,
        &state.cancellations,
        shared.options.clock.now_ms(),
        grace,
        &*shared.options.fault_log,
    ) else {
        return;
    };
    let clock = &state.job_clocks[&id];
    let kind = clock.kind;
    let root = clock.root.clone();
    let text = clock.stop.clone().unwrap_or_else(|| "cancelled by overlay registration".into());
    let message = format!(
        "builder pid {}: {} job for {root} did not stop within {} ms of the deadline stop: {text}",
        std::process::id(), kind_name(kind), grace.as_millis()
    );
    let failure = state.queue.fail(&id, &WatchSyncError::Failed(text)).err();
    state.deadline_exit = Some(message.clone());
    shared.notify();
    drop(guard);
    shared.job_line(&JobEvent::Fault { kind, root, message: message.clone() });
    shared.log(&message);
    if let Some(error) = failure {
        shared.log(&format!("builder queue: {error}"));
    }
}
