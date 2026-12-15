//! `serve --mcp` as the proxy to the machine server.

use super::install_liveness_watchdog::install_liveness_watchdog;
use super::install_ppid_watchdog::install_ppid_watchdog;
use ::cli_support_server::ServeEnv;
use ::server_core_allowlist::allowlist::ToolAllowlist;
use server_core_projects::DiskRoots;
use ::project_roots::resolve_repo_anchor;
use ::server_core_projects::projects::OpenProjects;
use ::tool_protocol::ProjectHandle;
use ::server_core_tools::protocol::ToolRegistry;
use ::server_host_control::control::reach_or_start_server;
use ::server_host_proxy::daemon::ClientHello;
use ::server_host_session::engine::Engine;
use ::server_host_session::protocol::Session;
use ::server_host_proxy::proxy::parse_daemon_retry;
use ::server_host_proxy::proxy::parse_host_ppid;
use ::server_host_proxy::proxy::run_proxy;
use ::server_host_proxy::proxy::ProxyLink;
use std::io::{BufRead, Write};
use std::path::Path;
use std::sync::Arc;

/// Proxies the session on `input`/`output` to the machine server of this user's state dir (`ProxyLink`,
/// `run_proxy`), finding or starting it in the background (`reach_or_start_server`). The state dir is decided
/// as every command decides it (`ServeEnv::state_dir_for_serve`): a set `CCTING_NO_DAEMON` gets its one
/// "ignored" line on `errors` (server spec rule 42), and a state dir that cannot be named is Err with the sentence naming the bad
/// value, before anything is served (rule 43). The client hello carries this process's pid, its host's
/// (`CCTING_HOST_PPID`, else its parent), `launch_dir`, `focus` and its raw `CCTING_MCP_TOOLS`. The link's
/// own session, anchored at `launch_dir` with the same focus and allowlist over `registry`, answers only the
/// handshake, `ping` and the listings; while no server serves the session, each other request is answered with the
/// error saying why (`ReachFailure`), and no index is ever opened here (rule 41). The parent-pid watchdog
/// (`install_ppid_watchdog`) exits the process when its host is gone, and the liveness watchdog beats through the
/// link. Before starting a server it stops one of an older release, its notices on stderr; while no server
/// serves the session it tries again with the `CCTING_DAEMON_RETRY_MS` backoff.
pub fn serve_through_server(
    launch_dir: &Path,
    focus: &[String],
    registry: ToolRegistry,
    env: &ServeEnv,
    input: impl BufRead,
    output: impl Write + Send + 'static,
    errors: &mut dyn Write,
) -> std::io::Result<()> {
    install_ppid_watchdog(env);
    let state = env.state_dir_for_serve(errors).map_err(std::io::Error::other)?;
    let tools = env.tools.clone().unwrap_or_default();
    let engine = Engine::new(registry, OpenProjects::new(Arc::new(opens_nothing), None));
    let local = Session::shared(Some(resolve_repo_anchor(&DiskRoots, launch_dir)), focus, Arc::new(engine))
        .with_allowlist(ToolAllowlist::told(&tools));
    let host = parse_host_ppid(env.host_ppid.as_deref());
    let hello = ClientHello {
        ccting_client: 1,
        pid: std::process::id(),
        host_pid: host.or(Some(env.parent_pid)),
        launch_dir: Some(launch_dir.to_string_lossy().into_owned()),
        focus: focus.to_vec(),
        tools,
    };
    let hello_line = serde_json::to_string(&hello).map_err(std::io::Error::other)?;
    let link = ProxyLink::new(&::server_host_proxy::daemon::TING, local, Box::new(output));
    let beat = link.clone();
    install_liveness_watchdog(env, move || beat.heartbeat());
    let version = env!("CARGO_PKG_VERSION");
    let connect = move || {
        // An older server is stopped first; one that stays (not proven, or still shutting down) after it
        // answered this launcher is the failure the proxy answers calls with.
        reach_or_start_server(&state, version, &hello_line, true).map_err(|f| f.to_string())
    };
    let retry = parse_daemon_retry(env.daemon_retry.as_deref(), env.daemon_retry_max.as_deref());
    run_proxy(link, connect, retry, input)
}

/// The local session's opener. The proxy sends the session no tool call, so it is never reached; it opens no
/// index all the same, because only the machine server opens projects.
fn opens_nothing(_: &Path) -> Result<Arc<dyn ProjectHandle>, String> {
    Err("serve --mcp opens no index; the Ting server answers tool calls.".to_string())
}
