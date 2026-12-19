use super::session_start::session_start;
use super::ClientPeers;
use ::server_core::allowlist::ToolAllowlist;
use ::server_core::anchor::resolve_repo_anchor;
use crate::engine::Engine;
use crate::protocol::Session;
use std::sync::Arc;

pub fn session_for_peers(
    peers: Option<&ClientPeers>,
    engine: Arc<Engine>,
    process_tools: Option<&str>,
) -> Session {
    session_start(peers, engine.builder.as_ref());
    let anchor = peers
        .and_then(|p| p.launch_dir.as_deref())
        .map(resolve_repo_anchor);
    let focus = peers.and_then(|p| p.focus.clone()).unwrap_or_default();
    let allowlist = match peers.and_then(|p| p.tools.as_deref()) {
        Some(tools) => ToolAllowlist::told(tools),
        None => ToolAllowlist::untold(process_tools),
    };
    Session::shared(anchor, &focus, engine)
        .with_allowlist(allowlist)
        .with_savings_peer(peers.and_then(|p| p.session.clone()), peers.and_then(|p| p.tokens_saved.clone()))
        .with_control_client(peers.is_some_and(|p| p.control))
}
