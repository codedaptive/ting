use server_core_projects::DiskRoots;
use server_tool_fake::SessionProbe;
use ::project_roots::resolve_repo_anchor;
use project_fake::open_fake_project;
use ::server_core_projects::projects::OpenProjects;
use ::server_core_tools::protocol::ToolRegistry;
use ::shared::test_repo::init_repo;
use ::shared::test_support::TempDir;
use serde_json::{json, Value};
use server_host_session::engine::Engine;
use server_host_session::protocol::Session;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

fn probe_engine(drops: Arc<AtomicUsize>) -> Engine {
    let mut registry = ToolRegistry::new();
    registry.register(Box::new(SessionProbe { drops, ..Default::default() }));
    tool_protocol::contracts::tool(registry.get("explore").unwrap());
    Engine::new(registry, OpenProjects::new(open_fake_project(), None))
}

fn dispatch(session: &Session, repo: &Path) -> Value {
    let request = json!({
        "jsonrpc": "2.0", "id": 1, "method": "tools/call",
        "params": {"name": "explore", "arguments": {
            "projectPath": repo, "has_builder": "forged",
            "_cgExploreSession": {"calls": 999}
        }}
    });
    let reply: Value = serde_json::from_str(&session.handle_line(&request.to_string()).unwrap()).unwrap();
    assert!(reply.get("error").is_none(), "{reply}");
    assert!(reply["result"].get("isError").is_none(), "{reply}");
    serde_json::from_str(reply["result"]["content"][0]["text"].as_str().unwrap()).unwrap()
}

#[test]
fn separate_sessions_on_one_engine_keep_their_state_isolated_across_threads() {
    let tmp = TempDir::new("session-slot-isolation");
    let repo = init_repo(&tmp.join("repo"));
    let drops = Arc::new(AtomicUsize::new(0));
    let engine = Arc::new(probe_engine(drops.clone()));
    let first = Session::shared(Some(resolve_repo_anchor(&DiskRoots, &repo)), &[], engine.clone());
    let second = Session::shared(Some(resolve_repo_anchor(&DiskRoots, &repo)), &[], engine.clone());
    std::thread::scope(|scope| {
        for session in [&first, &second] {
            let repo = &repo;
            scope.spawn(move || {
                for expected in 1..=4 {
                    assert_eq!(dispatch(session, repo)["calls"], json!(expected));
                }
            });
        }
    });
    assert_eq!(drops.load(Ordering::SeqCst), 0);
    drop(first);
    assert_eq!(drops.load(Ordering::SeqCst), 1);
    assert_eq!(dispatch(&second, &repo)["calls"], json!(5));
    drop(second);
    assert_eq!(drops.load(Ordering::SeqCst), 2);
    assert!(engine.registry.get("explore").is_some());
}

#[test]
fn client_accounts() {
    let tmp = TempDir::new("client-accounts");
    let repo = init_repo(&tmp.join("repo"));
    let anchor = || Some(resolve_repo_anchor(&DiskRoots, &repo));
    let requests = Arc::new(std::sync::Mutex::new(Vec::new()));
    let opened = requests.clone();
    let engine = Arc::new(probe_engine(Arc::default()).with_savings(move |key, enabled| {
        opened.lock().unwrap().push((key.map(str::to_owned), enabled));
        Box::new(savings_fake::TestSavings::new(enabled))
    }));
    let first = Session::for_client(anchor(), &[], engine.clone(), Some("one"), true);
    let second = Session::shared(anchor(), &[], engine);
    assert_eq!(dispatch(&first, &repo)["credit"], json!([true, 1]));
    assert_eq!(dispatch(&first, &repo)["credit"], json!([true, 0]));
    assert_eq!(dispatch(&second, &repo)["credit"], json!([false, 1]));
    assert_eq!(*requests.lock().unwrap(), [(Some("one".into()), true), (None, false)]);
    let bare = Session::shared(anchor(), &[], Arc::new(probe_engine(Arc::default())));
    assert_eq!(dispatch(&bare, &repo)["credit"], Value::Null);
}
