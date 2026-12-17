//! Reaching, or starting, the machine server of botlink's state dir.

use ::cli_support_server::ServeEnv;
use ::server_host_launch::control::reach_or_start_server;
use ::ccsrv_daemon::state_dir;
use ::server_host_proxy::daemon::ClientHello;
use ::ccsrv_ipc::LocalStream;

/// A connection, with `hello` sent, to the server of this release for the state dir `env` names, found or
/// started as every CLI command finds or starts it (`reach_or_start_server`). botlink prints none of the replace
/// step's lines (server spec rule 23). Err is the sentence botlink reports in its JSON: the state dir's own
/// error, or why the server could not be reached or started (`ReachFailure`'s text).
pub fn reach_bot_server(env: &ServeEnv, hello: &ClientHello) -> Result<LocalStream, String> {
    let version = env!("CARGO_PKG_VERSION");
    let state = state_dir(&::server_host_proxy::daemon::TING, env.state_dir.as_deref(), env.xdg_state_home.as_deref(), env.home.as_deref())?;
    let line = serde_json::to_string(hello).map_err(|e| e.to_string())?;
    reach_or_start_server(&state, version, &line, false).map_err(|failure| failure.to_string())
}
