use ::server_core::anchor::MISSING_PROJECT_PATH_TEXT;
use ::server_core::instructions::SERVER_INSTRUCTIONS;
use ::server_core_tools::protocol::fake_tool::echo;
use ::server_core_tools::protocol::ToolRegistry;
use ::server_core_wire::protocol::PROTOCOL_VERSION;
use serde_json::{json, Value};
use server_host_session::protocol::Session;

fn session() -> Session {
    let mut registry = ToolRegistry::new();
    registry.register(echo("explore"));
    Session::new(None, &[], registry)
}

fn result_of(session: &Session, method: &str, params: Value) -> Value {
    let line = json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params}).to_string();
    let reply: Value = serde_json::from_str(&session.handle_line(&line).unwrap()).unwrap();
    assert_eq!(reply["error"], Value::Null, "{reply}");
    reply["result"].clone()
}

#[test]
fn a_new_session_answers_initialize_and_connection_probes() {
    let params = json!({"protocolVersion": "2025-11-25", "capabilities": {}, "clientInfo": {"name": "test", "version": "0.0.0"}, "rootUri": "file:///nowhere"});
    let s = session();
    let result = result_of(&s, "initialize", params);
    assert_eq!(result["protocolVersion"], json!(PROTOCOL_VERSION));
    assert_eq!(result["capabilities"], json!({"tools": {}}));
    assert_eq!(result["serverInfo"]["name"], json!("ccting"));
    assert_eq!(result["instructions"], json!(SERVER_INSTRUCTIONS.as_str()));
    assert!(result["instructions"].as_str().unwrap().contains(MISSING_PROJECT_PATH_TEXT));

    assert_eq!(result_of(&s, "ping", json!({})), json!({}));
    assert_eq!(result_of(&s, "resources/list", json!({})), json!({"resources": []}));
    assert_eq!(result_of(&s, "resources/templates/list", json!({})), json!({"resourceTemplates": []}));
    assert_eq!(result_of(&s, "prompts/list", json!({})), json!({"prompts": []}));
}

#[test]
fn tools_list_applies_the_session_selection_to_registered_tools() {
    let mut registry = ToolRegistry::new();
    registry.register(echo("explore"));
    registry.register(echo("node"));
    let s = Session::new(None, &[], registry).with_allowlist(server_core::allowlist::ToolAllowlist::told("node"));
    let tools = result_of(&s, "tools/list", json!({}))["tools"].clone();
    assert_eq!(tools.as_array().unwrap().len(), 1);
    assert_eq!(tools[0]["name"], json!("node"));
}

#[test]
fn an_unknown_method_is_method_not_found_naming_it() {
    let line = json!({"jsonrpc": "2.0", "id": 9, "method": "ccting/noSuchRequest", "params": {}}).to_string();
    let reply: Value = serde_json::from_str(&session().handle_line(&line).unwrap()).unwrap();
    assert_eq!(
        reply,
        json!({"jsonrpc": "2.0", "id": 9, "error": {"code": -32601, "message": "Method not found: ccting/noSuchRequest"}})
    );
}
