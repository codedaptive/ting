//! Reaching, or starting, the machine server of botlink's state dir.

use super::LocalHttpUrl;
use ::cli_support::ServeEnv;
use ::server_host::control::reach_or_start_server;
use ::server_host::daemon::state_dir;
use ::server_host::daemon::ClientHello;
use ::server_host::http::{probe_http_server, read_http_port, HttpProbe};
use ::server_host::local_ipc::LocalStream;
use ::server_host::proxy::ReachFailure;

#[derive(Debug)]
pub enum BotServer {
    Socket(LocalStream),
    Http(LocalHttpUrl),
}

/// Prefer the socket. When the socket is inaccessible, only send session headers to a port
/// answering Ting's probe. The HTTP transport checks the version at initialize.
pub fn reach_bot_server(env: &ServeEnv, hello: &ClientHello) -> Result<BotServer, String> {
    let version = env!("CARGO_PKG_VERSION");
    let state = state_dir(env.state_dir.as_deref(), env.xdg_state_home.as_deref(), env.home.as_deref())?;
    let line = serde_json::to_string(hello).map_err(|e| e.to_string())?;
    match reach_or_start_server(&state, version, &line, false) {
        Ok(stream) => Ok(BotServer::Socket(stream)),
        Err(error @ (ReachFailure::PortHeld { .. } | ReachFailure::CannotCheck { .. })) => {
            // A sandbox may allow connecting to the port even when it denies a test bind.
            if let Ok(Some(port)) = read_http_port(&state.join("http-port")) {
                if matches!(probe_http_server(port), HttpProbe::Serves { .. }) {
                    return Ok(BotServer::Http(super::recorded_http_url::loopback_url(port)));
                }
            }
            Err(error.to_string())
        }
        Err(error) => Err(error.to_string()),
    }
}
