// codechi:test rit
use super::session_builder_support_tests::{assert_no_data_dir_env, ensures, marker, marker_in};
use crate::builder::test_builder::RecordingBuilder;
use super::Session;
use crate::engine::Engine;
use ::server_core::projects::{open_fake_project, OpenProjects};
use ::server_core::protocol::{CliIndexGate, SessionCall, Tool, ToolCall, ToolRegistry, ToolResult};
use ::shared::test_repo::TempDir;
use ::store::location::{DATABASE_FILENAME, DEFAULT_INDEX_DIR};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

/// Answers with the anchor root, the project path and the CLI index root its call carries, and counts its calls.
struct RootProbe {
    calls: Arc<AtomicUsize>,
}

impl Tool for RootProbe {
    fn name(&self) -> &str {
        "explore"
    }

    fn definition(&self) -> Value {
        json!({"name": self.name(), "inputSchema": {"type": "object"}})
    }

    fn call(&self, _: &ToolCall) -> Result<ToolResult, String> {
        Err("the session context was not dispatched".into())
    }

    fn call_in_session(&self, call: &ToolCall, session: &SessionCall<'_>) -> Result<ToolResult, String> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let seen = json!({
            "anchorRoot": call.anchor.root,
            "projectPath": call.project_path,
            "cliIndexRoot": session.cli_index_root,
        });
        Ok(ToolResult::text(seen.to_string()))
    }
}

/// Answers with whether its session has a builder and an on-demand sync handle, and counts its calls.
struct BuilderProbe {
    calls: Arc<AtomicUsize>,
}

impl Tool for BuilderProbe {
    fn name(&self) -> &str {
        "explore"
    }

    fn definition(&self) -> Value {
        json!({"name": self.name(), "inputSchema": {"type": "object"}})
    }

    fn call(&self, _: &ToolCall) -> Result<ToolResult, String> {
        Err("the session context was not dispatched".into())
    }

    fn call_in_session(&self, _: &ToolCall, session: &SessionCall<'_>) -> Result<ToolResult, String> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let seen = json!({"hasBuilder": session.has_builder, "freshSync": session.fresh_sync.is_some()});
        Ok(ToolResult::text(seen.to_string()))
    }
}

pub(super) struct FolderProbe;

impl Tool for FolderProbe {
    fn name(&self) -> &str {
        "explore"
    }

    fn definition(&self) -> Value {
        json!({"name": self.name(), "inputSchema": {"type": "object"}})
    }

    fn call(&self, _: &ToolCall) -> Result<ToolResult, String> {
        Err("the session context was not dispatched".into())
    }

    fn call_in_session(&self, call: &ToolCall, session: &SessionCall<'_>) -> Result<ToolResult, String> {
        if call.args.contains_key("probeSavings") {
            return Ok(ToolResult::text(json!(session.savings.map(|s| s.counts())).to_string()));
        }
        Ok(ToolResult::text(json!({"cliFolder": session.cli_folder}).to_string()))
    }
}

/// Finds one start uncovered, for the one data folder the call names.
struct UncoveredAt(PathBuf, Option<&'static str>);

impl CliIndexGate for UncoveredAt {
    fn uncovered(&self, tool: &str, start: &Path, _: &Path, folder: Option<&str>, _: &OpenProjects) -> bool {
        tool == "explore" && start == self.0 && folder == self.1
    }
}

fn session(control: bool, gate: Option<UncoveredAt>) -> (Session, Arc<AtomicUsize>) {
    let calls = Arc::new(AtomicUsize::new(0));
    let mut registry = ToolRegistry::new();
    registry.register(Box::new(RootProbe { calls: calls.clone() }));
    if let Some(gate) = gate {
        registry.set_cli_index_gate(Box::new(gate));
    }
    let engine = Engine::new(registry, OpenProjects::new(open_fake_project(), None));
    let session = Session::shared(None, &[], Arc::new(engine)).with_control_client(control);
    (session, calls)
}

fn reply(session: &Session, params: Value) -> Value {
    let request = json!({"jsonrpc": "2.0", "id": 8, "method": "ccting/cliToolCall", "params": params});
    serde_json::from_str(&session.handle_line(&request.to_string()).unwrap()).unwrap()
}

fn git_init(dir: &Path) {
    let status = Command::new("git").args(["init", "-q"]).current_dir(dir).status().unwrap();
    assert!(status.success(), "git init {}", dir.display());
}

fn text_of(reply: &Value) -> String {
    assert!(reply.get("error").is_none(), "{reply}");
    reply["result"]["content"][0]["text"].as_str().unwrap().to_string()
}

fn named(at: &Path) -> Value {
    json!({"code": -32602, "message": format!("Ting not initialized in {}", at.display()),
           "data": {"errorName": "notInitialized"}})
}

mod integration {
    use super::*;
    use super::super::session_cli_command_tests::{flat_index_with_stale_overlay, layered_index_with_stale_overlay, layered_engine};

    #[test]
    fn zit_cli_tool_call_layered_index_ignores_stale_overlay_record() {
        assert_no_data_dir_env();
        let index = TempDir::new("cli-tool-layered-overlay");
        let state = TempDir::new("cli-tool-layered-state");
        layered_index_with_stale_overlay(&index.path, &state.path);
        let calls = Arc::new(AtomicUsize::new(0));
        let mut registry = ToolRegistry::new();
        registry.register(Box::new(RootProbe { calls: calls.clone() }));
        let engine = layered_engine(registry, &state.path);
        let session = Session::shared(None, &[], Arc::new(engine)).with_control_client(true);
        let params = json!({"name": "explore", "arguments": {}, "start": index.path});
        let mut readiness = super::super::CallReadiness::Ready;
        let answer = session.cli_tool_call(Some(&params), &|_| {}, &mut readiness, &json!("cliToolCall")).unwrap();
        assert_eq!(answer["indexRoot"], json!(index.path));
        let seen: Value = serde_json::from_str(answer["content"][0]["text"].as_str().unwrap()).unwrap();
        assert_eq!(seen, json!({"anchorRoot": index.path, "projectPath": index.path, "cliIndexRoot": index.path}));
        assert_eq!(readiness, super::super::CallReadiness::Ready);
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn zit_cli_tool_call_flat_index_ignores_stale_overlay_record() {
        assert_no_data_dir_env();
        let index = TempDir::new("cli-tool-flat-overlay");
        let state = TempDir::new("cli-tool-flat-state");
        flat_index_with_stale_overlay(&index.path, &state.path);
        let calls = Arc::new(AtomicUsize::new(0));
        let mut registry = ToolRegistry::new();
        registry.register(Box::new(RootProbe { calls: calls.clone() }));
        let projects = OpenProjects::new(Arc::new(::tool_support::project::open_indexed_project), None);
        let mut engine = Engine::new(registry, projects).with_builder(Arc::new(RecordingBuilder::default()));
        engine.state_dir = Some(state.path.clone());
        let session = Session::shared(None, &[], Arc::new(engine)).with_control_client(true);
        let params = json!({"name": "explore", "arguments": {}, "start": index.path});
        let mut readiness = super::super::CallReadiness::Ready;
        let answer = session.cli_tool_call(Some(&params), &|_| {}, &mut readiness, &json!("cliToolCall")).unwrap();
        assert_eq!(answer["indexRoot"], json!(index.path));
        let seen: Value = serde_json::from_str(answer["content"][0]["text"].as_str().unwrap()).unwrap();
        assert_eq!(seen, json!({"anchorRoot": index.path, "projectPath": index.path, "cliIndexRoot": index.path}));
        assert_eq!(readiness, super::super::CallReadiness::Ready);
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn zit_cli_tool_call_over_the_ceiling_answers_the_lineage_guidance_without_the_tool() {
        let start = Path::new("/work/topic");
        let calls = Arc::new(AtomicUsize::new(0));
        let builder = Arc::new(RecordingBuilder::default());
        let mut registry = ToolRegistry::new();
        registry.register(Box::new(RootProbe { calls: calls.clone() }));
        let engine = Engine::new(registry, OpenProjects::new(open_fake_project(), None))
            .with_builder(builder.clone())
            .with_lineage_check(Arc::new(|_| Some(9)));
        let session = Session::shared(None, &[], Arc::new(engine)).with_control_client(true);
        let answer = reply(&session, json!({"name": "explore", "arguments": {}, "start": start}));
        assert_eq!(answer["result"], json!({"message": ::server_core::protocol::lineage_guidance(start, 9)}));
        assert_eq!((calls.load(Ordering::SeqCst), builder.asked()), (0, Vec::<String>::new()));
    }

    #[test]
    fn savings_come_from_each_tool_request() {
        let index = TempDir::new("cli-tool-savings");
        marker(&index.path);
        let mut registry = ToolRegistry::new();
        registry.register(Box::new(FolderProbe));
        let session = Session::new(None, &[], registry).with_control_client(true);
        for (env, want) in [(json!({"CODETEAM_SESSION": "team"}), "true"), (Value::Null, "false")] {
            let mut params = json!({"name":"explore", "start":index.path, "arguments":{"probeSavings":true}});
            if !env.is_null() {
                params["env"] = env;
            }
            assert_eq!(text_of(&reply(&session, params)), want);
        }
    }

    #[test]
    fn zit_cli_tool_call() {
        assert_no_data_dir_env();
        let outside = TempDir::new("cli-tool-call-outside");
        let index = TempDir::new("cli-tool-call-index");
        marker(&index.path);
        let sub = index.join("sub");
        std::fs::create_dir_all(sub.join(DEFAULT_INDEX_DIR)).unwrap();
        std::fs::write(sub.join(DEFAULT_INDEX_DIR).join(DATABASE_FILENAME), "").unwrap();
        let root = index.path.to_str().unwrap();
        let call = |arguments: Value, start: &Path| json!({"name": "explore", "arguments": arguments, "start": start});

        let (refused, calls) = session(false, None);
        assert_eq!(
            reply(&refused, call(json!({}), &index.path))["error"],
            json!({"code": -32600, "message": "ccting/cliToolCall is only for the ccting CLI"})
        );
        assert_eq!(calls.load(Ordering::SeqCst), 0);

        let (control, calls) = session(true, None);
        let tool = json!({"name": "explore", "arguments": {}});
        let with = |extra: Value| {
            let mut params = tool.clone();
            params.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
            params
        };
        let rows = [
            ("no start", with(json!({})), "Missing start"),
            ("blank start", with(json!({"start": " "})), "Missing start"),
            ("non-string start", with(json!({"start": 5})), "Missing start"),
            ("relative start", with(json!({"start": "rel"})), "The start must be an absolute path: rel"),
        ];
        for (case, params, message) in rows {
            assert_eq!(reply(&control, params)["error"], json!({"code": -32602, "message": message}), "{case}");
        }
        assert_eq!(calls.load(Ordering::SeqCst), 0);

        // From the root and from below it past a 0-byte index file: the root answers, stands as the absent
        // projectPath and the anchor, and the reply names it.
        let seen = json!({"anchorRoot": root, "projectPath": root, "cliIndexRoot": root});
        for start in [&index.path, &sub] {
            let answer = reply(&control, call(json!({}), start));
            assert_eq!(serde_json::from_str::<Value>(&text_of(&answer)).unwrap(), seen, "{}", start.display());
            assert_eq!(answer["result"]["indexRoot"], json!(root), "{}", start.display());
        }

        let guarded = text_of(&reply(&control, call(json!({"projectPath": outside.path}), &index.path)));
        let expected = format!("This Ting session answers only for the repository it was launched in, {root}, and its git worktrees");
        assert!(guarded.starts_with(&expected), "{guarded}");
        assert_eq!(calls.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn zit_cli_tool_call_answers_not_initialized_for_an_unindexed_start_or_an_uncovered_one() {
        assert_no_data_dir_env();
        let nested = TempDir::new("cli-tool-call-gate-nested");
        let index = TempDir::new("cli-tool-call-gate-index");
        marker(&index.path);
        let bare = TempDir::new("cli-tool-call-gate-bare");
        let call = |arguments: Value, start: &Path| json!({"name": "explore", "arguments": arguments, "start": start});
        let (control, calls) = session(true, Some(UncoveredAt(nested.path.clone(), None)));
        let rows = [
            ("unindexed start", call(json!({}), &bare.path), Some(named(&bare.path))),
            ("uncovered projectPath", call(json!({"projectPath": nested.path}), &index.path), Some(named(&nested.path))),
            ("relative projectPath starts at the root", call(json!({"projectPath": "x"}), &index.path), None),
            ("covered projectPath", call(json!({"projectPath": index.path}), &index.path), None),
        ];
        for (case, params, error) in rows {
            assert_eq!(reply(&control, params).get("error").cloned(), error, "{case}");
        }
        assert_eq!(calls.load(Ordering::SeqCst), 2);

        let (root_gated, _) = session(true, Some(UncoveredAt(index.path.clone(), None)));
        for arguments in [json!({"projectPath": "x"}), json!({})] {
            assert_eq!(reply(&root_gated, call(arguments.clone(), &index.path))["error"], named(&index.path), "{arguments}");
        }
    }

    #[test]
    fn zit_cli_tool_call_admits_a_nested_repository_under_the_index_root_and_refuses_outside_it() {
        assert_no_data_dir_env();
        let outer = TempDir::new("cli-tool-call-outer");
        let beyond = TempDir::new("cli-tool-call-beyond");
        let nested = outer.join("packages/inner");
        std::fs::create_dir_all(&nested).unwrap();
        git_init(&outer.path);
        git_init(&nested);
        marker(&outer.path);
        let root = outer.path.to_str().unwrap();
        let call = |project: &Path| {
            json!({"name": "explore", "arguments": {"projectPath": project}, "start": root})
        };
        let (control, calls) = session(true, None);

        let admitted: Value = serde_json::from_str(&text_of(&reply(&control, call(&nested)))).unwrap();
        assert_eq!(admitted["cliIndexRoot"], json!(root), "{admitted}");
        assert_eq!(calls.load(Ordering::SeqCst), 1);

        let refused = text_of(&reply(&control, call(&beyond.path)));
        let expected = format!("This Ting session answers only for the repository it was launched in, {root}, and its git worktrees");
        assert!(refused.starts_with(&expected), "{refused}");
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }

    /// The root is picked in the data folder the call names, and the gate is given that folder: a start below a
    /// root whose only index is in `.custom` resolves to it with that folder and is not initialized without one.
    #[test]
    fn zit_cli_tool_call_picks_the_root_in_the_calls_folder() {
        let index = TempDir::new("cli-tool-call-folder");
        marker_in(&index.path, ".custom");
        let sub = index.join("sub");
        std::fs::create_dir_all(&sub).unwrap();
        let call = |folder: Option<&str>| match folder {
            Some(folder) => json!({"name": "explore", "arguments": {}, "start": sub, "folder": folder}),
            None => json!({"name": "explore", "arguments": {}, "start": sub}),
        };
        let (control, calls) = session(true, None);
        let (gated, gated_calls) = session(true, Some(UncoveredAt(index.path.clone(), Some(".custom"))));
        assert_eq!(reply(&control, call(Some(".custom")))["result"]["indexRoot"], json!(index.path));
        assert_eq!(reply(&control, call(None))["error"], named(&sub));
        assert_eq!(reply(&gated, call(Some(".custom")))["error"], named(&index.path));
        assert_eq!((calls.load(Ordering::SeqCst), gated_calls.load(Ordering::SeqCst)), (1, 0));
    }

    /// The tool's session carries the call's folder: `.custom` at a root indexed in `.custom`, null with no
    /// folder at a root indexed in the default folder.
    #[test]
    fn zit_cli_tool_call_gives_the_tool_the_calls_folder() {
        assert_no_data_dir_env();
        let custom = TempDir::new("cli-tool-call-folder-custom");
        marker_in(&custom.path, ".custom");
        let own = TempDir::new("cli-tool-call-folder-own");
        marker(&own.path);
        let mut registry = ToolRegistry::new();
        registry.register(Box::new(FolderProbe));
        let engine = Engine::new(registry, OpenProjects::new(open_fake_project(), None));
        let session = Session::shared(None, &[], Arc::new(engine)).with_control_client(true);
        let rows = [
            ("folder .custom", json!({"name": "explore", "arguments": {}, "start": custom.path, "folder": ".custom"}), json!(".custom")),
            ("no folder", json!({"name": "explore", "arguments": {}, "start": own.path}), Value::Null),
        ];
        for (case, params, expected) in rows {
            let seen: Value = serde_json::from_str(&text_of(&reply(&session, params))).unwrap();
            assert_eq!(seen, json!({"cliFolder": expected}), "{case}");
        }
    }

    /// The builder holds the root in the call's folder (spec rule 39): a root indexed only in `.custom`, named by its
    /// folder, is ensured once as itself in `.custom`; a root indexed in `.ccting`, with no folder, is ensured
    /// once as itself in the server's own folder. Either way the tool has the builder and a fresh-sync handle.
    #[test]
    fn zit_cli_tool_call_has_the_builder_hold_the_root_in_the_calls_folder() {
        assert_no_data_dir_env();
        let custom = TempDir::new("cli-tool-call-builder-custom");
        marker_in(&custom.path, ".custom");
        let own = TempDir::new("cli-tool-call-builder-own");
        marker(&own.path);
        let custom_root = custom.path.to_str().unwrap();
        let own_root = own.path.to_str().unwrap();
        // (case, start, folder, ensures asked)
        let rows = [
            ("folder .custom", &custom.path, Some(".custom"), vec![format!("ensure {custom_root} {custom_root} in .custom")]),
            ("no folder", &own.path, None, vec![format!("ensure {own_root} {own_root}")]),
        ];
        for (case, start, folder, expected_ensures) in rows {
            let builder = Arc::new(RecordingBuilder::default());
            let calls = Arc::new(AtomicUsize::new(0));
            let mut registry = ToolRegistry::new();
            registry.register(Box::new(BuilderProbe { calls: calls.clone() }));
            let engine = Engine::new(registry, OpenProjects::new(open_fake_project(), None)).with_builder(builder.clone());
            let session = Session::shared(None, &[], Arc::new(engine)).with_control_client(true);
            let params = json!({"name": "explore", "arguments": {}, "start": start, "folder": folder});
            let answer = reply(&session, params);
            assert_eq!(answer["result"]["indexRoot"], json!(start), "{case}");
            let seen: Value = serde_json::from_str(&text_of(&answer)).unwrap();
            assert_eq!(seen, json!({"hasBuilder": true, "freshSync": true}), "{case}");
            assert_eq!(calls.load(Ordering::SeqCst), 1, "{case}");
            assert_eq!(ensures(&builder), expected_ensures, "{case}");
        }
    }
}
