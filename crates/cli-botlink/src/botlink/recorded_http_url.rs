//! The machine server's MCP URL from its recorded HTTP port.

use super::{bot_client_hello, reach_bot_server, BotServer, LocalHttpUrl};
use ::cli_support::ServeEnv;
use ::server_host::daemon::state_dir;
use ::server_host::daemon::ServerPaths;
use ::server_host::http::read_http_port;
use std::path::Path;

/// The server records the port before opening its socket, so there is no second startup wait.
pub fn recorded_http_url(env: &ServeEnv, launch_dir: &Path) -> Result<LocalHttpUrl, String> {
    if let BotServer::Http(url) = reach_bot_server(env, &bot_client_hello(env, launch_dir))? {
        return Ok(url);
    }
    let state = state_dir(env.state_dir.as_deref(), env.xdg_state_home.as_deref(), env.home.as_deref())?;
    let paths = ServerPaths::for_state_dir(&state)
        .ok_or_else(|| format!("the state directory {} names no HTTP port record", state.display()))?;
    let file = &paths.http_port_file;
    read_http_port(file)
        .map_err(|e| format!("cannot read the HTTP port record {}: {e}", file.display()))?
        .map(loopback_url)
        .ok_or_else(|| format!("the server recorded no HTTP port in {}", file.display()))
}

pub(super) fn loopback_url(port: u16) -> LocalHttpUrl {
    LocalHttpUrl { host: "127.0.0.1".to_string(), port, path: "/mcp".to_string() }
}
