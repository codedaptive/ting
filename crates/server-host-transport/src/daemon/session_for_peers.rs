//! The session of one connection.

use server_host_proxy::daemon::ClientPeers;
use ::server_core_allowlist::allowlist::ToolAllowlist;
use tool_protocol::Projects;
use ::project_roots::resolve_repo_anchor;
use crate::engine::Engine;
use crate::protocol::Session;
use std::sync::Arc;

/// The session for a connection whose hello gave `peers` (None: no hello), served from the server's shared
/// `engine`. Its scope is its client's own, as the fork's daemon builds it: the anchor of its launch directory
/// (none without one), its focus entries, and the allowlist its hello carried (`told`), or, from a client that
/// sent none, this process's `CCTING_MCP_TOOLS` (`process_tools`, `untold`). It is a control session, the only
/// kind answered `ccting/indexWrite`, when the hello was the ccting CLI's control hello (`ClientPeers::control`).
pub fn session_for_peers(
    peers: Option<&ClientPeers>,
    engine: Arc<Engine>,
    process_tools: Option<&str>,
) -> Session {
    let anchor = peers
        .and_then(|p| p.launch_dir.as_deref())
        .map(|dir| resolve_repo_anchor(engine.projects.root_probe(), dir));
    let focus = peers.and_then(|p| p.focus.clone()).unwrap_or_default();
    let allowlist = match peers.and_then(|p| p.tools.as_deref()) {
        Some(tools) => ToolAllowlist::told(tools),
        None => ToolAllowlist::untold(process_tools),
    };
    Session::for_client(
        anchor, &focus, engine,
        peers.and_then(|p| p.session.as_deref()),
        peers.is_some_and(|p| p.savings_line),
    )
        .with_allowlist(allowlist)
        .with_control_client(peers.is_some_and(|p| p.control))
}
