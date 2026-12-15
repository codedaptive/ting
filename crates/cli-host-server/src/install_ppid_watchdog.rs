//! The parent-pid watchdog of a `serve --mcp` process.

use ::cli_support_server::ServeEnv;
use ::server_host_proxy::proxy::current_parent_pid;
use ::server_host_proxy::proxy::parse_host_ppid;
use ::server_host_proxy::proxy::ppid_poll;
use ::server_host_proxy::proxy::spawn_ppid_watchdog;

/// Starts the parent-pid watchdog for the proxy (never the detached server, which outlives
/// every client on purpose): it exits this process once its parent or its host (`CCTING_HOST_PPID`) is
/// gone, which a host killed outright never signals through stdin. Not started when `CCTING_PPID_POLL_MS`
/// is `0` or the parent at startup is unknown (0); with init (1) as the parent there is no change to measure,
/// so it is started only to watch a host pid, as the fork does. Returns whether it was started.
pub fn install_ppid_watchdog(env: &ServeEnv) -> bool {
    let Some(poll) = ppid_poll(env.ppid_poll.as_deref()) else {
        return false;
    };
    let host = parse_host_ppid(env.host_ppid.as_deref());
    if env.parent_pid == 0 || (env.parent_pid == 1 && host.is_none()) {
        return false;
    }
    spawn_ppid_watchdog(env.parent_pid, host, poll, current_parent_pid, |reason| {
        eprintln!("[Ting MCP] Parent process exited ({reason}); shutting down.");
        std::process::exit(0);
    });
    true
}
