//! The liveness watchdog of a `serve --mcp` process.

use ::cli_support_server::ServeEnv;
use ::ccsrv_daemon::supervise::kill_wedged_process;
use ::ccsrv_daemon::supervise::liveness_timeout;
use ::ccsrv_daemon::supervise::spawn_liveness_watchdog;

/// Starts the liveness watchdog for this process (`spawn_liveness_watchdog`) with `beat` as its heartbeat, as
/// the fork installs one in every long-lived mode (server, proxy): a heartbeat silent for longer than
/// `CCTING_WATCHDOG_TIMEOUT_MS` (60 s) kills this process (`kill_wedged_process`), so the next launch starts
/// a fresh one instead of every request hanging on a wedged one. Returns whether it was started: not when
/// `CCTING_NO_WATCHDOG` opts out.
pub fn install_liveness_watchdog(env: &ServeEnv, beat: impl Fn() + Send + 'static) -> bool {
    let timeout = liveness_timeout(env.no_watchdog.as_deref(), env.watchdog_timeout.as_deref());
    let Some(timeout) = timeout else {
        return false;
    };
    spawn_liveness_watchdog(timeout, beat, |stalled| {
        kill_wedged_process(&::server_host_proxy::daemon::TING, std::process::id(), stalled)
    });
    true
}
