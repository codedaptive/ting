use super::*;
use project_fake::open_fake_project;
use server_core_projects::projects::OpenProjects;
use server_host_session::engine::Engine;

fn session(anchor: Option<root_api::RepoAnchor>, focus: &[String], registry: ToolRegistry) -> Session {
    Session::shared(
        anchor,
        focus,
        Arc::new(Engine::new(registry, OpenProjects::new(open_fake_project(), None))),
    )
}

pub(super) fn the_server_answers_a_client_over_a_pipe() {
    let tmp = TempDir::new("pipe");
    let repo = init_repo(&tmp.path.join("repo"));
    let wt = tmp.path.join("wt");
    git(
        &repo,
        &["worktree", "add", "-q", "-b", "wt", wt.to_str().unwrap()],
    );
    let other = init_repo(&tmp.path.join("other"));
    let calls = Arc::new(AtomicUsize::new(0));
    let mut registry = ToolRegistry::new();
    registry.register(Box::new(EchoTool {
        calls: calls.clone(),
    }));
    let focus: Vec<String> = ["src/", "lib", "src"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    let mut client = Client::start(session(
        Some(resolve_repo_anchor(&server_core_projects::DiskRoots, &repo.join("src"))),
        &focus,
        registry,
    ));

    let init = client.request(0, "initialize", json!({"protocolVersion": "2025-11-25", "capabilities": {}, "clientInfo": {"name": "test", "version": "0"}}));
    assert_eq!(init["result"]["protocolVersion"], json!("2024-11-05"));
    assert_eq!(init["result"]["capabilities"]["tools"], json!({}));
    assert_eq!(init["result"]["serverInfo"]["name"], json!("ccting"));
    assert!(init["result"]["instructions"]
        .as_str()
        .unwrap()
        .contains(MISSING_PROJECT_PATH_TEXT));

    let list = client.request(1, "tools/list", json!({}));
    assert_eq!(
        list["result"]["tools"][0]["name"],
        json!("explore")
    );
    assert_eq!(
        list["result"]["tools"][0]["inputSchema"]["required"],
        json!(["query", "projectPath"])
    );

    assert_eq!(
        client.call_text(2, json!({"query": "x"})),
        MISSING_PROJECT_PATH_TEXT
    );
    assert_eq!(calls.load(Ordering::SeqCst), 0);

    // A relative projectPath resolves against the launch directory (repo/src); the focus reaches the tool.
    let echoed = json_text(&client.call_text(3, json!({"query": "x", "projectPath": "app"})));
    let app = repo.join("src/app").to_str().unwrap().to_string();
    assert_eq!(echoed["projectPath"], json!(app));
    assert_eq!(echoed["args"], json!({"query": "x", "projectPath": app}));
    assert_eq!(echoed["focus"], json!(["src", "lib"]));

    let in_wt = json_text(&client.call_text(4, json!({"query": "x", "projectPath": wt})));
    assert_eq!(in_wt["projectPath"], json!(wt.to_str().unwrap()));
    assert_eq!(calls.load(Ordering::SeqCst), 2);

    let outside = client.call_text(5, json!({"query": "x", "projectPath": other}));
    assert!(
        outside.contains("answers only for the repository it was launched in"),
        "{outside}"
    );
    assert!(outside.contains(repo.to_str().unwrap()), "{outside}");
    assert_eq!(calls.load(Ordering::SeqCst), 2);

    let unknown = client.request(
        6,
        "tools/call",
        json!({"name": "nope", "arguments": {"projectPath": repo}}),
    );
    assert_eq!(unknown["error"]["code"], json!(-32602));
    let missing = client.request(7, "no/such/method", json!({}));
    assert_eq!(
        missing["error"],
        json!({"code": -32601, "message": "Method not found: no/such/method"})
    );

    client.close();
}

#[test]
fn a_line_that_is_not_json_gets_a_parse_error_and_the_session_goes_on() {
    let mut client = Client::start(session(None, &[], ToolRegistry::new()));
    let writer = client.to_server.as_mut().unwrap();
    writeln!(writer, "{{oops").unwrap();
    let mut answer = String::new();
    client.from_server.read_line(&mut answer).unwrap();
    let reply: Value = serde_json::from_str(&answer).unwrap();
    assert_eq!(
        reply,
        json!({"jsonrpc": "2.0", "id": null, "error": {"code": -32700, "message": "Parse error: invalid JSON"}})
    );
    assert_eq!(client.request(1, "ping", json!({}))["result"], json!({}));
    client.close();
}
