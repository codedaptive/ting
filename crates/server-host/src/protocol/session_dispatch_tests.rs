// codechi:test rit
use ::server_core::protocol::fake_tool::echo;
use super::Session;
use ::server_core::protocol::ToolRegistry;
use ::server_core::protocol::PROTOCOL_VERSION;
use ::server_core::anchor::MISSING_PROJECT_PATH_TEXT;
use ::server_core::instructions::SERVER_INSTRUCTIONS;
use serde_json::{json, Value};
use ::shared::PROGRAM_NAME;

#[test]
fn executable_hints_use_program_name_in_the_initialize_result() {
    let result = result_of(&session(), "initialize", json!({}));
    assert_eq!(result["serverInfo"]["name"], json!("ccting"));
    let instructions = result["instructions"].as_str().unwrap();
    let hint = format!("mention that the user can index it with `{PROGRAM_NAME} init` in that project.");
    assert!(instructions.contains(&hint), "{instructions}");
}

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
fn initialize_answers_the_handshake_without_opening_anything() {
    let params = json!({"protocolVersion": "2025-11-25", "capabilities": {}, "clientInfo": {"name": "test", "version": "0.0.0"}, "rootUri": "file:///nowhere"});
    let result = result_of(&session(), "initialize", params);
    assert_eq!(result["protocolVersion"], json!(PROTOCOL_VERSION));
    assert_eq!(result["capabilities"], json!({"tools": {}}));
    assert_eq!(result["serverInfo"]["name"], json!("ccting"));
    assert_eq!(result["instructions"], json!(SERVER_INSTRUCTIONS.as_str()));
    assert!(result["instructions"]
        .as_str()
        .unwrap()
        .contains(MISSING_PROJECT_PATH_TEXT));
}

#[test]
fn the_probes_get_empty_answers_not_method_not_found() {
    let s = session();
    assert_eq!(result_of(&s, "ping", json!({})), json!({}));
    assert_eq!(
        result_of(&s, "resources/list", json!({})),
        json!({"resources": []})
    );
    assert_eq!(
        result_of(&s, "resources/templates/list", json!({})),
        json!({"resourceTemplates": []})
    );
    assert_eq!(
        result_of(&s, "prompts/list", json!({})),
        json!({"prompts": []})
    );
}

#[test]
fn tools_list_shows_the_registry_with_project_path_required() {
    let tools = result_of(&session(), "tools/list", json!({}))["tools"].clone();
    assert_eq!(tools.as_array().unwrap().len(), 1);
    assert_eq!(tools[0]["name"], json!("explore"));
    assert_eq!(
        tools[0]["inputSchema"]["required"],
        json!(["query", "projectPath"])
    );
}

#[test]
fn an_unknown_method_is_method_not_found_naming_it() {
    let line =
        json!({"jsonrpc": "2.0", "id": 9, "method": "ccting/noSuchRequest", "params": {}})
            .to_string();
    let reply: Value = serde_json::from_str(&session().handle_line(&line).unwrap()).unwrap();
    assert_eq!(
        reply,
        json!({"jsonrpc": "2.0", "id": 9, "error": {"code": -32601, "message": "Method not found: ccting/noSuchRequest"}})
    );
}

#[test]
fn initialized_sent_as_a_request_is_not_answered() {
    let line = json!({"jsonrpc": "2.0", "id": 4, "method": "initialized"}).to_string();
    assert_eq!(session().handle_line(&line), None);
}
