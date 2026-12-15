//! The machine server's MCP URL from its recorded HTTP port.

use super::bot_client_hello::bot_client_hello;
use super::reach_bot_server::reach_bot_server;
use cli_botlink_args::LocalHttpUrl;
use ::cli_support_server::ServeEnv;
use ::server_host_proxy::daemon::state_dir;
use ::server_host_proxy::daemon::ServerPaths;
use ::server_host_transport::http::read_http_port;
use std::path::Path;
use std::time::{Duration, Instant};

/// How long to wait for the port record once the server answers on its socket: the server records its HTTP port
/// just after its socket starts accepting (`daemon_start.rs`), so a server this call just started may answer
/// before the record exists. The same 6 seconds a launcher waits for a server it started to answer.
const HTTP_PORT_WAIT: Duration = Duration::from_secs(6);
const POLL: Duration = Duration::from_millis(25);

/// `http://127.0.0.1:<port>/mcp` on the port the server of the state dir `env` names records, once that server
/// is found or started (`reach_bot_server`, with botlink's hello for `launch_dir`; that connection is closed at
/// once). The record is read every 25 ms for up to `HTTP_PORT_WAIT`. Err: `reach_bot_server`'s error, a record
/// that cannot be read, or no record after the wait (MCP over HTTP may be off; the server's log says why).
pub fn recorded_http_url(env: &ServeEnv, launch_dir: &Path) -> Result<LocalHttpUrl, String> {
    drop(reach_bot_server(env, &bot_client_hello(env, launch_dir))?);
    let state = state_dir(env.state_dir.as_deref(), env.xdg_state_home.as_deref(), env.home.as_deref())?;
    let paths = ServerPaths::for_state_dir(&::server_host_proxy::daemon::TING, &state)
        .ok_or_else(|| format!("the state directory {} names no HTTP port record", state.display()))?;
    let file = &paths.http_port_file;
    let deadline = Instant::now() + HTTP_PORT_WAIT;
    loop {
        let read = read_http_port(file)
            .map_err(|e| format!("cannot read the HTTP port record {}: {e}", file.display()))?;
        if let Some(port) = read {
            return Ok(LocalHttpUrl {
                host: "127.0.0.1".to_string(),
                port,
                path: "/mcp".to_string(),
            });
        }
        if Instant::now() >= deadline {
            return Err(format!(
                "the server answered on its socket but recorded no HTTP port in {} within {} seconds (MCP over \
                 HTTP may be off; its log {} says why)",
                file.display(),
                HTTP_PORT_WAIT.as_secs(),
                paths.log_file.display()
            ));
        }
        std::thread::sleep(POLL);
    }
}
