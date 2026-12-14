use super::handle_orphans::fixture_answer;
use tool_orphans_handler::{orphans_definition, OrphansTool};
use ::tool_protocol::Tool;
use tool_support_registry::ProjectTool;
use serde_json::json;

#[test]
fn orphans_definition_includes_answer_checkpoint_properties() {
    let tool = OrphansTool { project: ProjectTool { name: "orphans", definition: orphans_definition, answer: |p, a, _| fixture_answer(p, a), worktree_notice: true } };
    tool_protocol::contracts::tool(&tool);
    let mut expected = orphans_definition();
    let properties = expected["inputSchema"]["properties"].as_object_mut().unwrap();
    properties.insert("fresh".into(), json!({"type":"boolean", "description":"Wait (bounded) until the index matches the working tree, then answer; ends a successful answer with a Checkpoint line."}));
    properties.insert("checkpoint".into(), json!({"type":"boolean", "description":"End the answer with a Checkpoint line (git HEAD, hash of uncommitted changes, files the index has not caught up with) without waiting."}));
    assert_eq!(tool.definition(), expected);
}

// Pin the root through trusted session context. Normal root selection probes a physical index.
mod integration {
    use super::*;
    use tool_protocol::{FreshSync, FreshSyncError, ProjectHandle, Projects, RepoAnchor, SessionCall, ToolCall, ToolListing};
    use shared::test_repo::git;
    use shared::test_support::TempDir;
    use project_fake::FakeProject;
    use graph_api::StoreBatch;
    use std::path::{Path, PathBuf};
    use std::sync::{Arc, Mutex};

    struct Fixture;

    impl ToolListing for Fixture {
        fn is_listed(&self, name: &str) -> bool { name == "orphans" }
    }

    impl Projects for Fixture {
        fn open(&self, root: &Path) -> Result<Arc<dyn ProjectHandle>, String> {
            self.open_in(root, None)
        }

        fn open_in(&self, root: &Path, folder: Option<&str>) -> Result<Arc<dyn ProjectHandle>, String> {
            if root.ends_with("closed") || !matches!(folder, None | Some("other")) {
                return Err("unavailable".into());
            }
            Ok(Arc::new(FakeProject::with_rows(root, &StoreBatch::default()).unwrap()))
        }
    }

    #[derive(Default)]
    struct RecordingSync(Mutex<Vec<PathBuf>>);

    impl FreshSync for RecordingSync {
        fn sync_now(&self, root: &Path) -> Result<usize, FreshSyncError> {
            self.0.lock().unwrap().push(root.to_path_buf());
            std::fs::remove_file(root.join("pending.rs")).unwrap();
            Ok(1)
        }
    }

    fn fresh_fixture() -> (TempDir, PathBuf, ToolCall, OrphansTool) {
        let tmp = TempDir::new("orphans-fresh-route");
        let root = tmp.path.clone();
        git(&root, &["init", "-q"]);
        git(&root, &["commit", "--allow-empty", "-q", "-m", "init"]);
        std::fs::write(root.join("pending.rs"), "fn pending() {}\n").unwrap();
        let call = ToolCall {
            project_path: root.clone(),
            focus: vec![],
            args: json!({"base": "HEAD", "fresh": true}).as_object().unwrap().clone(),
            anchor: RepoAnchor { launch_dir: root.clone(), root: root.clone(), common_dir: None },
            projects: Arc::new(Fixture),
        };
        let tool = OrphansTool { project: ProjectTool {
            name: "orphans", definition: orphans_definition, answer: |p, a, _| fixture_answer(p, a), worktree_notice: true,
        }};
        (tmp, root, call, tool)
    }

    #[test]
    fn rit_tool_fresh_route_session_syncs_index_root() {
        let (_tmp, root, call, tool) = fresh_fixture();
        tool_protocol::contracts::fresh_sync::done(&RecordingSync::default(), &fresh_fixture().1,
            std::time::Duration::ZERO, Ok(1));
        let sync = RecordingSync::default();
        let slot = Mutex::new(None);
        tool_protocol::contracts::projects(&Fixture, &root);
        tool_protocol::contracts::tool_listing(&Fixture, &["orphans"]);
        let session = SessionCall::new(&slot, true, &Fixture).with_cli_index_root(&root).with_fresh_sync(&sync);

        let result = tool.call_in_session(&call, &session).unwrap();

        let text = &result.content[0].text;
        assert!(!result.is_error, "{text}");
        assert_eq!(*sync.0.lock().unwrap(), vec![root]);
        assert!(text.lines().next().unwrap().starts_with("orphans — "), "{text}");
        assert!(text.contains("added symbols: 0"), "{text}");
        let last = text.lines().last().unwrap();
        assert!(last.starts_with("Checkpoint:") && last.contains("fresh=yes"), "{last}");
    }

    #[test]
    fn fresh_route_without_sync_reports_read_only() {
        let (_tmp, root, call, tool) = fresh_fixture();
        let slot = Mutex::new(None);
        let session = SessionCall::new(&slot, false, &Fixture).with_cli_index_root(&root);
        let result = tool.call_in_session(&call, &session).unwrap();

        assert!(!result.is_error, "{}", result.content[0].text);
        assert!(result.content[0].text.ends_with("Note: the index could not be synced (this session holds the index read-only); 1 file is pending, and this answer may not reflect them."), "{}", result.content[0].text);
    }

    #[test]
    fn bare_call_requires_an_index_before_opening_the_project() {
        let (_tmp, root, call, tool) = fresh_fixture();
        let result = tool.call(&call).unwrap();
        assert!(!result.is_error);
        assert_eq!(result.content[0].text, tool_support_registry::not_indexed_text(&root));
    }
}
