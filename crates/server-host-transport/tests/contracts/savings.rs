use project_fake::test_graph::{source_project, symbol};
use root_memory::MemoryRoots;
use serde_json::{json, Value};
use server_core_projects::projects::OpenProjects;
use server_core_tools::protocol::ToolRegistry;
use server_host_session::engine::Engine;
use server_host_proxy::daemon::parse_client_hello_line;
use server_host_transport::daemon::session_for_peers;
use ccsrv_mcp::HttpApp;
use server_host_transport::http::TingHttp;
use server_savings::Account;
use shared::test_support::TempDir;
use shared_model::NodeKind;
use std::sync::Arc;
use tool_nav_search::search::{handle_search, search_definition, SearchTool};
use tool_support_registry::ProjectTool;
use tool_node_handler::{handle_node, node_definition, NodeTool};

#[test]
fn real_answer() {
    let dir = TempDir::new("saved-answer");
    let root = dir.path.clone();
    let mut roots = MemoryRoots::default();
    roots.indexes.insert((root.clone(), None));
    let projects = OpenProjects::new(Arc::new(|path| {
        let node = symbol("id", NodeKind::Function, "parseWidget", "a.rs", 1);
        let text = format!("fn parseWidget() {{}}\n// {}", "x".repeat(8000));
        Ok(Arc::new(source_project(path.to_str().unwrap(), &[("a.rs", &text)], &[node], &[])))
    }), None).with_root_probe(Arc::new(roots));
    let mut tools = ToolRegistry::new();
    tools.register(Box::new(SearchTool { project: ProjectTool {
        name: "search", definition: search_definition, answer: handle_search, worktree_notice: true,
    }}));
    tools.register(Box::new(NodeTool { project: ProjectTool {
        name: "node", definition: node_definition, answer: handle_node, worktree_notice: true,
    }}));
    let state = root.clone();
    let engine = Engine::new(tools, projects).with_savings(move |key, enabled| {
        Box::new(Account::new(&state, None, key, enabled))
    });
    let http = TingHttp { engine: Arc::new(engine), process_tools: None };
    let launch = ("Ccting-Launch-Dir".into(), root.display().to_string());
    let headers = [launch.clone(), ("Ccting-Session".into(), "team".into())];
    let session = http.open_session(&headers);
    let request = json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{
        "name":"search","arguments":{"projectPath":root,"query":"parseWidget","session":"forged"}
    }}).to_string();
    let answer = |session: &server_host_session::protocol::Session| {
        let reply: Value = serde_json::from_str(&session.handle_line(&request).unwrap()).unwrap();
        let text = reply["result"]["content"][0]["text"].as_str().unwrap();
        assert!(text.contains("parseWidget"), "{reply}");
        text.to_owned()
    };
    let first = answer(&session);
    assert!(first.starts_with("[ccting] saved ≈ "), "{first}");
    assert!(!answer(&session).contains("saved ≈"));
    assert!(!answer(&http.open_session(&headers)).contains("saved ≈"));
    assert!(!answer(&http.open_session(&[launch])).contains("saved ≈"));
    let hello = json!({"ccting_client":1,"pid":1,"launchDir":root,"savingsLine":true});
    let peers = parse_client_hello_line(&hello.to_string()).unwrap();
    let local = session_for_peers(Some(&peers), http.engine.clone(), None);
    let request = json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{
        "name":"node","arguments":{"projectPath":root,"symbol":"parseWidget"}
    }});
    let reply: Value = serde_json::from_str(&local.handle_line(&request.to_string()).unwrap()).unwrap();
    let line = reply["result"]["content"][0]["text"].as_str().unwrap();
    assert!(line.starts_with("[ccting] saved ≈ ") && line.contains("parseWidget"), "{reply}");
    let log = std::fs::read_to_string(root.join("savings.jsonl")).unwrap();
    let rows: Vec<Value> = log.lines().map(|line| serde_json::from_str(line).unwrap()).collect();
    assert_eq!(rows.len(), 5);
    assert_eq!(rows[0]["verb"], "search");
    assert_eq!(rows[0]["session"], "team");
    let saved = rows[0]["baseline_tokens"].as_u64().unwrap() - rows[0]["output_tokens"].as_u64().unwrap();
    assert!(saved > 0);
    assert_eq!(rows[1]["baseline_tokens"], 0);
    assert_eq!(rows[2]["baseline_tokens"], 0);
    assert_eq!(rows[3]["session"], "");
    assert_eq!(rows[3]["baseline_tokens"], rows[0]["baseline_tokens"]);
    assert_eq!(rows[4]["verb"], "node");
    assert_eq!(rows[4]["session"], "");
    assert!(rows[4]["baseline_tokens"].as_u64().unwrap() > rows[4]["output_tokens"].as_u64().unwrap());
}
