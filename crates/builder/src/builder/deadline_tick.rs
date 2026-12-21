use std::collections::HashMap;
use std::sync::{atomic::AtomicBool, Arc};
use std::time::Duration;

use super::check_deadlines::check_deadlines;
use super::job_clock::JobClock;
use super::kind_name::kind_name;
use ::host_lock::fault_log::FaultLog;
use ::watch_sync::WatchSyncError;

pub(super) fn deadline_tick(
    clocks: &mut HashMap<String, JobClock>,
    flags: &HashMap<String, Arc<AtomicBool>>,
    workers: &HashMap<String, Box<dyn Fn() + Send>>,
    deadline_exit: &mut Option<String>,
    now_ms: u64,
    grace: Duration,
    log: &dyn FaultLog,
) -> Option<(String, String, Option<WatchSyncError>)> {
    if deadline_exit.is_some() {
        return None;
    }
    let id = check_deadlines(clocks, flags, now_ms, grace, log)?;
    let clock = &clocks[&id];
    let text = clock.stop.as_deref().unwrap_or("cancelled by overlay registration");
    let message = format!(
        "builder pid {}: {} job for {} did not stop within {} ms of the deadline stop: {text}",
        std::process::id(), kind_name(clock.kind), clock.root, grace.as_millis()
    );
    if let Some(kill) = workers.get(&id) {
        kill();
        return Some((id, message, None));
    }
    *deadline_exit = Some(message.clone());
    Some((id, message, Some(WatchSyncError::Failed(text.into()))))
}
