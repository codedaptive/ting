//! The environment `serve` reads.

use super::serve_mode::ServeMode;
use std::path::PathBuf;

/// Everything `serve` takes from its process rather than its arguments, read once (`ServeEnv::from_process`)
/// so the command itself is testable with any environment. The default is the proxy with every variable unset.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ServeEnv {
    pub mode: ServeMode,
    /// `CCTING_NO_DAEMON`, its raw value: set to any value it is ignored, with one line on stderr saying so
    /// (`state_dir_for_serve`).
    pub no_daemon: Option<String>,
    /// `CCTING_MCP_TOOLS`: this process's tool allowlist.
    pub tools: Option<String>,
    /// `CCTING_PROJECT_IDLE_TIMEOUT_MS`: how long an open project may go unused.
    pub project_idle: Option<String>,
    /// `CCTING_STATE_DIR`: where the machine server lives.
    pub state_dir: Option<String>,
    /// `XDG_STATE_HOME`: the default state dir is `<it>/ccting` when absolute.
    pub xdg_state_home: Option<String>,
    /// `HOME`: the default state dir is `~/.local/state/ccting` when `XDG_STATE_HOME` is not absolute.
    pub home: Option<PathBuf>,
    /// `CCTING_HOST_PPID`: the MCP host's pid past a launcher shim.
    pub host_ppid: Option<String>,
    /// `CCTING_PPID_POLL_MS`: the parent-pid watchdog's interval (`0` turns it off).
    pub ppid_poll: Option<String>,
    /// `CCTING_DAEMON_CLIENT_SWEEP_MS`: the server's dead-client sweep interval (`0` turns it off).
    pub client_sweep: Option<String>,
    /// `CCTING_DAEMON_INSTALL_CHECK_MS`: the server's install check interval (`0` turns it off).
    pub install_check: Option<String>,
    /// `CCTING_STARTUP_HANDSHAKE_TIMEOUT_MS`: how long a session may go without its first byte (`0`: forever).
    pub startup_handshake: Option<String>,
    /// `CCTING_NO_WATCHDOG`: truthy turns the liveness watchdog off.
    pub no_watchdog: Option<String>,
    /// `CCTING_WATCHDOG_TIMEOUT_MS`: how long the liveness watchdog's heartbeat may stall.
    pub watchdog_timeout: Option<String>,
    /// `CCTING_DAEMON_RETRY_MS`: a proxy with no server tries the server again after this (`0`: never).
    pub daemon_retry: Option<String>,
    /// `CCTING_DAEMON_RETRY_MAX_MS`: the longest wait between those tries.
    pub daemon_retry_max: Option<String>,
    /// This process's parent pid, captured first thing at startup: a launcher killed in the first moments
    /// would otherwise leave the watchdog comparing against init.
    pub parent_pid: u32,
    /// The executable the index builder runs as (`<program> builder`) in the machine server: this binary, which
    /// `cli::run` sets, as it is not in the environment. None (the default, and `from_process`'s) starts no
    /// builder, so the server serves from the indexes that exist.
    pub builder_program: Option<PathBuf>,
}
