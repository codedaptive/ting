use super::ServeMode;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ServeEnv {
    pub mode: ServeMode,
    pub login_service: bool,
    pub no_daemon: Option<String>,
    pub session: Option<String>,
    pub tokens_saved: Option<String>,
    pub tools: Option<String>,
    pub project_idle: Option<String>,
    pub fault_log: Option<String>,
    pub state_dir: Option<String>,
    pub xdg_state_home: Option<String>,
    pub home: Option<PathBuf>,
    pub host_ppid: Option<String>,
    pub ppid_poll: Option<String>,
    pub client_sweep: Option<String>,
    pub install_check: Option<String>,
    pub startup_handshake: Option<String>,
    pub no_watchdog: Option<String>,
    pub watchdog_timeout: Option<String>,
    pub daemon_retry: Option<String>,
    pub daemon_retry_max: Option<String>,
    pub parent_pid: u32,
    pub builder_program: Option<PathBuf>,
}
