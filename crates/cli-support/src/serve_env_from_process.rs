use super::{ServeEnv, ServeMode};
use ::server_core::allowlist::MCP_TOOLS_ENV;
use ::server_core::projects::PROJECT_IDLE_ENV;
use ::server_core::serve_env::{DAEMON_INTERNAL_ENV, HOST_PPID_ENV, LOGIN_SERVICE_ENV};

fn truthy(value: Option<String>) -> bool {
    value.is_some_and(|v| !v.is_empty() && v != "0" && !v.eq_ignore_ascii_case("false"))
}

impl ServeEnv {
    pub fn from_process(env: &dyn Fn(&str) -> Option<String>, parent_pid: u32) -> ServeEnv {
        ServeEnv {
            mode: if truthy(env(DAEMON_INTERNAL_ENV)) {
                ServeMode::Server
            } else {
                ServeMode::Proxy
            },
            login_service: truthy(env(LOGIN_SERVICE_ENV)),
            no_daemon: env("CCTING_NO_DAEMON"),
            session: env("CODETEAM_SESSION"),
            tokens_saved: env("CCTING_TOKENS_SAVED"),
            tools: env(MCP_TOOLS_ENV),
            project_idle: env(PROJECT_IDLE_ENV),
            fault_log: env(::server_core::fault_log::FAULT_LOG_ENV),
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
