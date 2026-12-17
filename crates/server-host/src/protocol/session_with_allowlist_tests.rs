// codechi:test rit
use ::server_core::protocol::fake_tool::echo;
use super::Session;
use ::server_core::protocol::ToolRegistry;
use ::server_core::allowlist::ToolAllowlist;
use serde_json::{json, Value};

fn listed(session: &Session) -> Value {
    let line = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"}).to_string();
    let reply: Value = serde_json::from_str(&session.handle_line(&line).unwrap()).unwrap();
    reply["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].clone())
        .collect()
}

fn registry() -> ToolRegistry {
    let mut registry = ToolRegistry::new();
    registry.register(echo("explore"));
    registry.register(echo("node"));
    registry
}

#[test]
fn a_new_session_has_no_allowlist_and_lists_the_default_surface() {
    let session = Session::new(None, &[], registry());
    assert_eq!(session.allowlist, ToolAllowlist::default());
    assert_eq!(listed(&session), json!(["explore"]));
}

#[test]
fn the_allowlist_given_decides_the_listing() {
    let session = Session::new(None, &[], registry()).with_allowlist(ToolAllowlist::told("node"));
    assert_eq!(session.allowlist, ToolAllowlist::told("node"));
    assert_eq!(listed(&session), json!(["node"]));
}
