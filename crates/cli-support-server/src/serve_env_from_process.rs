//! `ServeEnv::from_process`.

use super::serve_env::ServeEnv;
use super::serve_mode::ServeMode;
use ::server_core_allowlist::allowlist::MCP_TOOLS_ENV;
use ::server_core_projects::projects::PROJECT_IDLE_ENV;
use ::server_core_wire::serve_env::DAEMON_INTERNAL_ENV;
use ::server_core_wire::serve_env::HOST_PPID_ENV;

impl ServeEnv {
    /// The environment `env` describes (one variable's value by name; `std::env::var(..).ok()` in the binary)
    /// for a process whose parent was `parent_pid` at startup. The mode: a truthy `CCTING_DAEMON_INTERNAL`
    /// makes this process the server; otherwise it is the proxy. Truthy is set, non-empty, and neither `0` nor
    /// `false` (any case). `CCTING_NO_DAEMON` chooses nothing: its raw value is kept in `no_daemon`, so serving
    /// can say it is ignored. The builder program is not the environment's: it is left None.
    pub fn from_process(env: &dyn Fn(&str) -> Option<String>, parent_pid: u32) -> ServeEnv {
        let internal = env(DAEMON_INTERNAL_ENV)
            .is_some_and(|v| !v.is_empty() && v != "0" && !v.eq_ignore_ascii_case("false"));
        ServeEnv {
            mode: if internal { ServeMode::Server } else { ServeMode::Proxy },
            no_daemon: env("CCTING_NO_DAEMON"),
            tools: env(MCP_TOOLS_ENV),
            project_idle: env(PROJECT_IDLE_ENV),
            state_dir: env("CCTING_STATE_DIR"),
            xdg_state_home: env("XDG_STATE_HOME"),
            home: env("HOME").filter(|h| !h.is_empty()).map(Into::into),
            host_ppid: env(HOST_PPID_ENV),
            ppid_poll: env("CCTING_PPID_POLL_MS"),
            client_sweep: env("CCTING_DAEMON_CLIENT_SWEEP_MS"),
            install_check: env("CCTING_DAEMON_INSTALL_CHECK_MS"),
            startup_handshake: env("CCTING_STARTUP_HANDSHAKE_TIMEOUT_MS"),
            no_watchdog: env("CCTING_NO_WATCHDOG"),
            watchdog_timeout: env("CCTING_WATCHDOG_TIMEOUT_MS"),
            daemon_retry: env("CCTING_DAEMON_RETRY_MS"),
            daemon_retry_max: env("CCTING_DAEMON_RETRY_MAX_MS"),
            parent_pid,
            builder_program: None,
        }
    }
}
