use super::install_liveness_watchdog;
use super::install_ppid_watchdog;
use ::cli_support::ServeEnv;
use ::server_core::allowlist::ToolAllowlist;
use ::server_core::anchor::resolve_repo_anchor;
use ::server_core::projects::OpenProjects;
use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::ToolRegistry;
use ::server_host::control::{reach_or_start_server, unreachable_fault};
use ::server_host::daemon::ClientHello;
use ::server_host::engine::Engine;
use ::server_host::protocol::Session;
use ::server_host::proxy::parse_daemon_retry;
use ::server_host::proxy::parse_host_ppid;
use ::server_host::proxy::run_proxy;
use ::server_host::proxy::HeldPort;
use ::server_host::proxy::ProxyLink;
use std::io::{BufRead, Write};
use std::path::Path;
use std::sync::Arc;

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
    let engine = Engine::new(registry, OpenProjects::new(Arc::new(opens_nothing), None))
        .with_vcs_root(Arc::new(|p| ::shared::git::working_copy_root(&::shared::git::default_vcs(), p)));
    let local = Session::shared(Some(resolve_repo_anchor(launch_dir)), focus, Arc::new(engine))
        .with_allowlist(ToolAllowlist::told(&tools));
    let host = parse_host_ppid(env.host_ppid.as_deref());
    let hello = ClientHello {
        ccting_client: 1,
        session: env.session.clone().unwrap_or_default(),
        tokens_saved: env.tokens_saved.clone().unwrap_or_default(),
        pid: std::process::id(),
        host_pid: host.or(Some(env.parent_pid)),
        launch_dir: Some(launch_dir.to_string_lossy().into_owned()),
        focus: focus.to_vec(),
        tools,
    };
    let hello_line = serde_json::to_string(&hello).map_err(std::io::Error::other)?;
    let link = ProxyLink::new(local, Box::new(output));
    let beat = link.clone();
    let faults = ::cli_support::process_fault_log(env.fault_log.as_deref(), &state);
    install_liveness_watchdog(env, &state, faults.clone(), move || beat.heartbeat());
    let version = env!("CARGO_PKG_VERSION");
    let connect = move || {
        let started = std::time::Instant::now();
        let link = reach_or_start_server(&state, version, &hello_line, true, HeldPort::RetrySocket);
        unreachable_fault(faults.as_ref(), &state, None, link.is_ok(), started.elapsed());
        link.map_err(|f| f.to_string())
    };
    let retry = parse_daemon_retry(env.daemon_retry.as_deref(), env.daemon_retry_max.as_deref());
    run_proxy(link, connect, retry, input)
}

fn opens_nothing(_: &Path) -> Result<Arc<dyn ProjectHandle>, String> {
    Err("serve --mcp opens no index; the Ting server answers tool calls.".to_string())
}
