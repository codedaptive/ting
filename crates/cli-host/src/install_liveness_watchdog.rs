use super::on_wedged::on_wedged;
use ::cli_support::ServeEnv;
use ::host_lock::fault_log::FaultLog;
use ::server_host::supervise::{kill_wedged_process, liveness_timeout, spawn_liveness_watchdog};
use std::path::Path;
use std::sync::Arc;

pub fn install_liveness_watchdog(
    env: &ServeEnv,
    state: &Path,
    faults: Arc<dyn FaultLog>,
    beat: impl Fn() + Send + 'static,
) -> bool {
    let Some(timeout) = liveness_timeout(env.no_watchdog.as_deref(), env.watchdog_timeout.as_deref()) else {
        return false;
    };
    let state = state.to_owned();
    spawn_liveness_watchdog(timeout, beat, move |stalled| {
        on_wedged(faults.as_ref(), &state, stalled, |lost| {
            kill_wedged_process(std::process::id(), lost)
        });
    });
    true
}
