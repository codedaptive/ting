use super::fixture::engine;
use ::server_core::allowlist::ToolAllowlist;
use server_core_projects::DiskRoots;
use ::project_roots::resolve_repo_anchor;
use ::project_roots::MISSING_PROJECT_PATH_TEXT;
use ::server_core_tools::protocol::fake_tool::echo;
use ::server_core_tools::protocol::fake_tool::FailingTool;
use ::server_core_tools::protocol::ToolRegistry;
use ::shared::test_repo::init_repo;
use ::shared::test_repo::TempDir;
use serde_json::{json, Value};
use server_host_session::protocol::Session;
use std::sync::Arc;

fn call(session: &Session, params: Value) -> Value {
    let line = json!({"jsonrpc": "2.0", "id": 5, "method": "tools/call", "params": params}).to_string();
    serde_json::from_str(&session.handle_line(&line).unwrap()).unwrap()
}

fn text_of(reply: &Value) -> String {
    assert_eq!(reply["result"]["isError"], Value::Null, "{reply}");
    reply["result"]["content"][0]["text"].as_str().expect("text").to_string()
}

fn allow_session(repo: &std::path::Path, allowlist: ToolAllowlist) -> Session {
    let mut registry = ToolRegistry::new();
    registry.register(echo("explore"));
    registry.register(Box::new(FailingTool));
    tool_protocol::contracts::tool(registry.get("explore").unwrap());
    tool_protocol::contracts::tool(registry.get("fail").unwrap());
    Session::shared(Some(resolve_repo_anchor(&DiskRoots, repo)), &[], Arc::new(engine(registry))).with_allowlist(allowlist)
}

fn allow_call(session: &Session, name: &str, arguments: Value) -> Value {
    call(session, json!({"name": name, "arguments": arguments}))
}

#[test]
fn a_tool_the_allowlist_leaves_out_is_refused_as_an_error_without_running() {
    let tmp = TempDir::new("allow-refuse");
    let repo = init_repo(&tmp.join("repo"));
    let told = allow_session(&repo, ToolAllowlist::told("explore"));
    assert_eq!(text_of(&allow_call(&told, "fail", json!({}))), MISSING_PROJECT_PATH_TEXT);
    let refused = allow_call(&told, "fail", json!({"projectPath": repo}));
    assert_eq!(
        refused["result"],
        json!({"content": [{"type": "text", "text": "Error: Tool fail is not enabled for this session (CCTING_MCP_TOOLS)"}], "isError": true})
    );
    let untold = allow_session(&repo, ToolAllowlist::untold(Some("explore")));
    let refused = allow_call(&untold, "fail", json!({"projectPath": repo}));
    assert_eq!(
        refused["result"]["content"][0]["text"],
        json!("Error: Tool fail is disabled via CCTING_MCP_TOOLS")
    );
}

#[test]
fn an_allowed_tool_runs_and_with_no_allowlist_an_unlisted_tool_runs_too() {
    let tmp = TempDir::new("allow-pass");
    let repo = init_repo(&tmp.join("repo"));
    let s = allow_session(&repo, ToolAllowlist::told("explore"));
    text_of(&allow_call(&s, "explore", json!({"projectPath": repo})));
    let open = allow_session(&repo, ToolAllowlist::told(""));
    let reply = allow_call(&open, "fail", json!({"projectPath": repo}));
    assert_eq!(reply["error"]["message"], json!("Internal error: boom"));
}

#[test]
fn session_scope() {
    let tmp = TempDir::new("scope");
    let repo = init_repo(&tmp.join("repo"));
    let mut registry = ToolRegistry::new();
    registry.register(echo("explore"));
    let engine = Arc::new(engine(registry));
    for (focus, expected) in [
        (vec!["src/", "lib", "src"], json!(["src", "lib"])),
        (vec!["src", "."], json!([])),
        (vec![], json!([])),
    ] {
        let entries = focus.into_iter().map(String::from).collect::<Vec<_>>();
        let s = Session::shared(Some(resolve_repo_anchor(&DiskRoots, &repo)), &entries, engine.clone());
        let args = json!({"projectPath":repo,"__cgSessionFocus":["wrong"],"__cgSessionTools":1,"_cgExploreSession":2});
        let echo: Value = serde_json::from_str(&text_of(&allow_call(&s, "explore", args))).unwrap();
        assert_eq!(echo["focus"], expected);
        assert_eq!(echo["args"], json!({"projectPath":repo}));
        assert_eq!(echo["anchorRoot"], json!(repo));
        assert!(engine.projects.roots().is_empty());
    }
}
