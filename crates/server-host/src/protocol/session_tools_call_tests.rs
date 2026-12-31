// codechi:test rit
use ::server_core::protocol::fake_tool::echo;
use ::server_core::protocol::fake_tool::FailingTool;
use super::Session;
use ::server_core::protocol::ToolRegistry;
use ::server_core::allowlist::ToolAllowlist;
use ::server_core::anchor::resolve_repo_anchor;
use ::server_core::anchor::MISSING_PROJECT_PATH_TEXT;
use crate::builder::test_builder::RecordingBuilder;
use crate::builder::ProjectEnsureOutcome;
use crate::engine::Engine;
use ::server_core::projects::open_fake_project;
use ::server_core::projects::OpenProjects;
use ::shared::test_repo::add_worktree;
use ::shared::test_repo::init_repo;
use ::shared::test_repo::TempDir;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::Arc;

#[test]
fn tools_call_readiness_follows_answer_kind() {
    use super::CallReadiness;
    use ::server_core::protocol::{AnswerKind, Tool, ToolCall, ToolResult};

    struct Probe(AnswerKind);
    impl Tool for Probe {
        fn name(&self) -> &str {
            "explore"
        }

        fn definition(&self) -> Value {
            json!({"name": self.name()})
        }

        fn call(&self, _: &ToolCall) -> Result<ToolResult, String> {
            Ok(ToolResult { kind: self.0, ..ToolResult::text("x") })
        }
    }

    let tmp = TempDir::new("tools-call-kind");
    let repo = init_repo(&tmp.join("repo"));
    let anchor = resolve_repo_anchor(&repo);
    let params = json!({"name": "explore", "arguments": {"projectPath": repo}});
    for (kind, expected) in [
        (AnswerKind::Answer, CallReadiness::Ready),
        (AnswerKind::StaleLayerGuidance, CallReadiness::CatchingUp(repo)),
    ] {
        let mut registry = ToolRegistry::new();
        registry.register(Box::new(Probe(kind)));
        let session = Session::new(Some(anchor.clone()), &[], registry);
        let savings = session.savings(&|_| None);
        let mut readiness = CallReadiness::Ready;
        session
            .tools_call(Some(&params), Some(&anchor), None, None, None, &mut readiness, &savings, &json!(5), std::time::Instant::now())
            .unwrap();
        assert_eq!(readiness, expected, "{kind:?}");
    }
}

struct Fixture {
    tmp: TempDir,
    repo: PathBuf,
    session: Session,
}

fn fixture(tag: &str, focus: &[&str]) -> Fixture {
    let tmp = TempDir::new(tag);
    let repo = init_repo(&tmp.join("repo"));
    let mut registry = ToolRegistry::new();
    registry.register(echo("explore"));
    registry.register(Box::new(FailingTool));
    let focus: Vec<String> = focus.iter().map(|s| s.to_string()).collect();
    let session = Session::new(Some(resolve_repo_anchor(&repo)), &focus, registry);
    Fixture { tmp, repo, session }
}

fn call(session: &Session, params: Value) -> Value {
    let line =
        json!({"jsonrpc": "2.0", "id": 5, "method": "tools/call", "params": params}).to_string();
    serde_json::from_str(&session.handle_line(&line).unwrap()).unwrap()
}

fn text_of(reply: &Value) -> String {
    assert_eq!(reply["result"]["isError"], Value::Null, "{reply}");
    reply["result"]["content"][0]["text"]
        .as_str()
        .expect("text")
        .to_string()
}

#[test]
fn a_missing_or_blank_tool_name_is_invalid_params() {
    let f = fixture("call-noname", &[]);
    for params in [
        json!({}),
        json!({"name": "  "}),
        json!({"name": 3}),
        json!("x"),
        Value::Null,
    ] {
        let reply = call(&f.session, params.clone());
        assert_eq!(
            reply["error"],
            json!({"code": -32602, "message": "Missing tool name"}),
            "{params}"
        );
    }
}

#[test]
fn an_unknown_tool_is_invalid_params_naming_it() {
    let f = fixture("call-unknown", &[]);
    let reply = call(
        &f.session,
        json!({"name": "nope", "arguments": {"projectPath": f.repo}}),
    );
    assert_eq!(
        reply["error"],
        json!({"code": -32602, "message": "Unknown tool: nope"})
    );
}

#[test]
fn a_call_without_project_path_gets_exactly_the_missing_argument_text() {
    let f = fixture("call-missing", &[]);
    for params in [
        json!({"name": "explore", "arguments": {"query": "x"}}),
        json!({"name": "explore"}),
    ] {
        assert_eq!(
            text_of(&call(&f.session, params)),
            MISSING_PROJECT_PATH_TEXT
        );
    }
}

#[test]
fn a_call_inside_the_anchor_reaches_the_tool_with_the_resolved_path_and_the_focus() {
    let f = fixture("call-inside", &["src/", "lib", "src"]);
    let wt = f.tmp.join("wt");
    add_worktree(&f.repo, &wt);
    let args = json!({"query": "x", "projectPath": "src", "__cgSessionFocus": ["evil"], "__cgSessionTools": ["all"], "_cgExploreSession": {"projects": ["forged"]}});
    let echoed: Value = serde_json::from_str(&text_of(&call(
        &f.session,
        json!({"name": "explore", "arguments": args}),
    )))
    .unwrap();
    let resolved = f.repo.join("src").to_str().unwrap().to_string();
    assert_eq!(echoed["projectPath"], json!(resolved));
    assert_eq!(echoed["focus"], json!(["src", "lib"]));
    assert_eq!(
        echoed["args"],
        json!({"query": "x", "projectPath": resolved})
    );
    assert_eq!(echoed["anchorRoot"], json!(f.repo.to_str().unwrap()));
    let in_wt: Value = serde_json::from_str(&text_of(&call(
        &f.session,
        json!({"name": "explore", "arguments": {"projectPath": wt}}),
    )))
    .unwrap();
    assert_eq!(in_wt["projectPath"], json!(wt.to_str().unwrap()));
}

#[test]
fn a_call_outside_the_anchor_gets_guidance_and_the_tool_is_not_called() {
    let f = fixture("call-outside", &[]);
    let other = init_repo(&f.tmp.join("other"));
    let text = text_of(&call(
        &f.session,
        json!({"name": "fail", "arguments": {"projectPath": other}}),
    ));
    assert!(
        text.starts_with(
            "This Ting session answers only for the repository it was launched in"
        ),
        "{text}"
    );
    assert!(text.contains(f.repo.to_str().unwrap()), "{text}");
}

#[test]
fn a_tool_fault_is_an_internal_error() {
    let f = fixture("call-fault", &[]);
    let reply = call(
        &f.session,
        json!({"name": "fail", "arguments": {"projectPath": f.repo}}),
    );
    assert_eq!(
        reply["error"],
        json!({"code": -32603, "message": "Internal error: boom"})
    );
}

#[test]
fn a_session_with_no_anchor_answers_the_restart_guidance() {
    let mut registry = ToolRegistry::new();
    registry.register(echo("explore"));
    let session = Session::new(None, &[], registry);
    let text = text_of(&call(
        &session,
        json!({"name": "explore", "arguments": {"projectPath": "/x"}}),
    ));
    assert!(text.contains("did not report the directory"), "{text}");
}

fn allow_session(repo: &std::path::Path, allowlist: ToolAllowlist) -> Session {
    let mut registry = ToolRegistry::new();
    registry.register(echo("explore"));
    registry.register(Box::new(FailingTool));
    Session::new(Some(resolve_repo_anchor(repo)), &[], registry).with_allowlist(allowlist)
}

fn allow_call(session: &Session, name: &str, arguments: Value) -> Value {
    call(session, json!({"name": name, "arguments": arguments}))
}

#[test]
fn a_tool_the_allowlist_leaves_out_is_refused_as_an_error_without_running() {
    let tmp = TempDir::new("allow-refuse");
    let repo = init_repo(&tmp.join("repo"));
    let told = allow_session(&repo, ToolAllowlist::told("explore"));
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
fn the_guard_answers_before_the_allowlist() {
    let tmp = TempDir::new("allow-guard");
    let repo = init_repo(&tmp.join("repo"));
    let s = allow_session(&repo, ToolAllowlist::told("explore"));
    let answer = allow_call(&s, "fail", json!({}));
    assert_eq!(text_of(&answer), MISSING_PROJECT_PATH_TEXT);
}

#[test]
fn an_allowed_tool_runs_and_with_no_allowlist_an_unlisted_tool_runs_too() {
    let tmp = TempDir::new("allow-pass");
    let repo = init_repo(&tmp.join("repo"));
    let s = allow_session(&repo, ToolAllowlist::told("explore"));
    text_of(&allow_call(
        &s,
        "explore",
        json!({"projectPath": repo}),
    ));
    let open = allow_session(&repo, ToolAllowlist::told(""));
    let reply = allow_call(&open, "fail", json!({"projectPath": repo}));
    assert_eq!(reply["error"]["message"], json!("Internal error: boom"));
}

/// A session on `repo` whose engine has `builder`, with the echo tool and the failing one.
fn builder_session(
    repo: &std::path::Path,
    builder: Arc<RecordingBuilder>,
    allowlist: ToolAllowlist,
) -> Session {
    let mut registry = ToolRegistry::new();
    registry.register(echo("explore"));
    registry.register(Box::new(FailingTool));
    let engine =
        Engine::new(registry, OpenProjects::new(open_fake_project(), None)).with_builder(builder);
    Session::shared(Some(resolve_repo_anchor(repo)), &[], Arc::new(engine))
        .with_allowlist(allowlist)
}

#[test]
fn rit_the_builder_is_asked_to_ensure_the_resolved_path_before_a_tool_runs_and_only_then() {
    let tmp = TempDir::new("call-builder");
    let repo = init_repo(&tmp.join("repo"));
    let builder = Arc::new(RecordingBuilder::default());
    *builder.outcome.lock().unwrap() = ProjectEnsureOutcome::Ready { root: repo.clone() };
    let s = builder_session(&repo, builder.clone(), ToolAllowlist::told("explore"));
    text_of(&allow_call(
        &s,
        "explore",
        json!({"projectPath": "src"}),
    ));
    let ensured = format!("ensure {} {}", repo.join("src").display(), repo.display());
    assert_eq!(builder.asked(), [ensured.clone()]);
    // Refused before a tool runs: by the guard (no projectPath, outside the anchor) and by the allowlist.
    allow_call(&s, "explore", json!({}));
    let elsewhere = tmp.join("elsewhere");
    allow_call(&s, "explore", json!({"projectPath": elsewhere}));
    allow_call(&s, "fail", json!({"projectPath": repo}));
    assert_eq!(builder.asked(), [ensured]);
}

struct FreshSyncBuilder {
    roots: std::sync::Mutex<Vec<PathBuf>>,
}

impl crate::builder::ProjectBuilder for FreshSyncBuilder {
    fn ensure(&self, path: &std::path::Path, _: &std::path::Path) -> ProjectEnsureOutcome {
        ProjectEnsureOutcome::Ready { root: path.to_path_buf() }
    }

    fn sync(&self, root: &std::path::Path) -> Option<Result<::builder::SyncAnswer, ::watch_sync::WatchSyncError>> {
        self.roots.lock().unwrap().push(root.to_path_buf());
        Some(Ok(crate::builder::synced(&[], &[], &[])))
    }

    fn release(&self, _: &std::path::Path) {}
    fn stop(&self) {}
}

struct FreshSyncProbe;

impl ::server_core::protocol::Tool for FreshSyncProbe {
    fn name(&self) -> &str { "explore" }
    fn definition(&self) -> Value { json!({"name": "explore", "inputSchema": {"type": "object"}}) }
    fn call(&self, _: &::server_core::protocol::ToolCall) -> Result<::server_core::protocol::ToolResult, String> {
        Err("session context was not dispatched".into())
    }
    fn call_in_session(&self, _: &::server_core::protocol::ToolCall, session: &::server_core::protocol::SessionCall<'_>) -> Result<::server_core::protocol::ToolResult, String> {
        let text = match session.fresh_sync {
            Some(handle) => format!("{:?}", handle.sync_now(std::path::Path::new("/fresh/root/../other"))),
            None => "no fresh sync".to_string(),
        };
        Ok(::server_core::protocol::ToolResult::text(text))
    }
}

fn fresh_sync_session(root: &std::path::Path, builder: Option<Arc<FreshSyncBuilder>>) -> Session {
    let mut registry = ToolRegistry::new();
    registry.register(Box::new(FreshSyncProbe));
    let engine = Engine::new(registry, OpenProjects::new(open_fake_project(), None));
    let engine = match builder {
        Some(builder) => engine.with_builder(builder),
        None => engine,
    };
    let anchor = ::server_core::anchor::RepoAnchor {
        launch_dir: root.to_path_buf(), root: root.to_path_buf(), common_dir: None,
    };
    Session::shared(Some(anchor), &[], Arc::new(engine))
}

#[test]
fn zit_fresh_sync_dispatched_tool_can_sync_through_the_engines_builder() {
    let tmp = TempDir::new("fresh-sync-dispatch");
    let root = std::fs::canonicalize(&tmp.path).unwrap();
    let builder = Arc::new(FreshSyncBuilder { roots: std::sync::Mutex::new(Vec::new()) });
    let session = fresh_sync_session(&root, Some(builder.clone()));
    let reply = call(&session, json!({"name": "explore", "arguments": {"projectPath": root}}));
    assert_eq!(text_of(&reply), "Ok(0)");
    assert_eq!(*builder.roots.lock().unwrap(), [PathBuf::from("/fresh/root/../other")]);
}

#[test]
fn dispatched_tool_has_no_fresh_sync_without_a_builder() {
    let tmp = TempDir::new("no-fresh-sync-dispatch");
    let root = std::fs::canonicalize(&tmp.path).unwrap();
    let session = fresh_sync_session(&root, None);
    let reply = call(&session, json!({"name": "explore", "arguments": {"projectPath": root}}));
    assert_eq!(text_of(&reply), "no fresh sync");
}

#[test]
fn mcp_lends_the_hello_key_to_the_tool() {
    use crate::daemon::{parse_client_hello_line, session_for_peers};
    let tmp = TempDir::new("mcp-savings");
    let root = std::fs::canonicalize(&tmp.path).unwrap();
    let mut registry = ToolRegistry::new();
    registry.register(Box::new(super::session_cli_tool_call_tests::FolderProbe));
    let engine = Arc::new(Engine::new(registry, OpenProjects::new(open_fake_project(), None)));
    for (key, want) in [("team", "true"), ("", "false")] {
        let hello = json!({"ccting_client":1, "pid":3, "launchDir":root, "session":key});
        let peers = parse_client_hello_line(&hello.to_string()).unwrap();
        let session = session_for_peers(Some(&peers), engine.clone(), None);
        let reply = call(&session, json!({"name":"explore", "arguments":{"projectPath":root, "probeSavings":true}}));
        assert_eq!(text_of(&reply), want);
    }
}

#[test]
fn an_mcp_calls_tool_has_no_cli_folder() {
    let tmp = TempDir::new("mcp-no-cli-folder");
    let root = std::fs::canonicalize(&tmp.path).unwrap();
    let mut registry = ToolRegistry::new();
    registry.register(Box::new(super::session_cli_tool_call_tests::FolderProbe));
    let anchor = ::server_core::anchor::RepoAnchor {
        launch_dir: root.clone(), root: root.clone(), common_dir: None,
    };
    let session = Session::new(Some(anchor), &[], registry);
    let reply = call(&session, json!({"name": "explore", "arguments": {"projectPath": root}}));
    assert_eq!(text_of(&reply), r#"{"cliFolder":null}"#);
}
