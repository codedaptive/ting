//! `http_port`: the server's MCP-over-HTTP port, recorded before any server runs.

use cli_host_harness::InstallEnv;
use ::server_host_proxy::daemon::{ensure_state_dir, ServerPaths};
use ::server_host_transport::http::read_http_port;
use std::path::Path;

/// The port recorded in `state_dir`'s `http-port`, else the one `env.system` picks and records there. The state dir
/// is created first as the server creates it (`ensure_state_dir`), since its paths exist only for an existing dir.
/// Each error names the path it concerns.
pub(super) fn http_port(env: &InstallEnv, state_dir: &Path) -> Result<u16, String> {
    ensure_state_dir(state_dir).map_err(|e| format!("cannot create {}: {e}", state_dir.display()))?;
    let paths = ServerPaths::for_state_dir(&::server_host_proxy::daemon::TING, state_dir)
        .ok_or_else(|| format!("cannot read the state dir {}", state_dir.display()))?;
    let file = &paths.http_port_file;
    match read_http_port(file).map_err(|e| format!("cannot read {}: {e}", file.display()))? {
        Some(port) => Ok(port),
        None => env.system.pick_http_port(file).map_err(|e| format!("cannot record a port in {}: {e}", file.display())),
    }
}
