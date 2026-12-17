use serde_json::{json, Value};
use server_core_projects::projects::OpenProjects;
use project_fake::open_fake_project;
use server_core_tools::protocol::ToolRegistry;
use server_tool_fake::echo;
use server_host_session::engine::Engine;
use ccsrv_mcp::HttpApp;
use server_host_transport::http::TingHttp;
use shared::{test_repo::init_repo, test_support::TempDir};
use std::sync::Arc;

#[test]
fn http_launch_headers_scope_a_session_and_override_process_tools() {
    let tmp = TempDir::new("http-launch");
    let root = init_repo(&tmp.join("repo"));
    let mut tools = ToolRegistry::new();
    tools.register(echo("explore"));
    let engine = Engine::new(tools, OpenProjects::new(open_fake_project(), None));
    let app = TingHttp { engine: Arc::new(engine), process_tools: Some("node".into()) };
    let request = json!({"jsonrpc":"2.0", "id":1, "method":"tools/call", "params":{
        "name":"explore", "arguments":{"projectPath":"."}
    }})
    .to_string();
    let session = app.open_session(&[
        ("Ccting-Launch-Dir".into(), root.display().to_string()),
        ("Ccting-Focus".into(), "src, lib".into()),
        ("Ccting-Tools".into(), "explore".into()),
    ]);
    let reply: Value = serde_json::from_str(&session.handle_line(&request).unwrap()).unwrap();
    let call: Value = serde_json::from_str(reply["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(call["anchorRoot"], json!(root));
    assert_eq!(call["focus"], json!(["src", "lib"]));
    let legacy = app.open_session(&[("Codegraph-Launch-Dir".into(), root.display().to_string())]);
    let reply: Value = serde_json::from_str(&legacy.handle_line(&request).unwrap()).unwrap();
    assert!(reply["result"]["content"][0]["text"].as_str().unwrap().contains("Restart the session"));
}
