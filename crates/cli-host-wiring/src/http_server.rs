//! `http_server`: the server the MCP entries reach over HTTP, and the login service that keeps it running.

use super::http_port::http_port;
use cli_host_harness::InstallEnv;
use super::server_state_dir::server_state_dir;
use cli_host_service::ServiceManager;
use ::shared::PROGRAM_NAME;
use std::io::Write;
use std::path::{Path, PathBuf};

/// For an OS with a login service, its manager, the server's state dir (`server_state_dir`) and its HTTP port
/// (`http_port`, which records one when none is). For an OS without one (Windows), Ok(None) and a `note:` on `out`
/// that the entries run `ours serve --mcp` instead. Err when the state dir or the port cannot be had; the caller
/// then writes stdio entries.
pub(super) fn http_server(env: &InstallEnv, ours: &Path, out: &mut dyn Write) -> Result<Option<(ServiceManager, PathBuf, u16)>, String> {
    let Some(manager) = ServiceManager::for_os(env.os) else {
        let _ = writeln!(
            out,
            "note: {PROGRAM_NAME} has no login service on this OS in this release, so the MCP entries run {} serve --mcp",
            ours.display()
        );
        return Ok(None);
    };
    let state = server_state_dir(env)?;
    let port = http_port(env, &state)?;
    Ok(Some((manager, state, port)))
}
