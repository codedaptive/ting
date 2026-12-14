use ::tool_protocol::{Tool, ToolResult};
use repo_state_worktrees::WorktreeIndexMismatch;
use serde_json::{json, Map, Value};
use tool_protocol::ProjectHandle;
use tool_support_registry::ProjectTool;

fn definition() -> Value {
    json!({"name":"sample","inputSchema":{"type":"object","properties":{"query":{"type":"string"}},"required":["query"]}})
}

fn answer(_: &dyn ProjectHandle, _: &Map<String, Value>, _: Option<&WorktreeIndexMismatch>) -> ToolResult {
    ToolResult::text("unused")
}

#[test]
fn project_tool_definition_includes_answer_checkpoint_properties() {
    let tool = ProjectTool { name: "sample", definition, answer, worktree_notice: false };
    assert_eq!(
        tool.definition(),
        json!({"name":"sample","inputSchema":{"type":"object","properties":{"query":{"type":"string"},"fresh":{"type":"boolean","description":"Wait (bounded) until the index matches the working tree, then answer; ends a successful answer with a Checkpoint line."},"checkpoint":{"type":"boolean","description":"End the answer with a Checkpoint line (git HEAD, hash of uncommitted changes, files the index has not caught up with) without waiting."}},"required":["query"]}})
    );
}

mod integration {
    use super::*;
    use crate::index_root_fixture_tests::completed;
    use crate::index_root_fixture_tests::wire_call;
    use tool_session_fake::Session;
    use ::tool_protocol::{FreshSync, FreshSyncError, SessionCall};
    use std::path::{Path, PathBuf};
    use std::sync::Mutex;
    use shared::test_support::TempDir;
    use crate::index_root_fixture_tests::index_at;

    #[derive(Default)]
    struct RecordingSync(Mutex<Vec<PathBuf>>);

    impl FreshSync for RecordingSync {
        fn sync_now(&self, root: &Path) -> Result<usize, FreshSyncError> {
            self.0.lock().unwrap().push(root.to_path_buf());
            std::fs::remove_file(root.join("pending.rs")).unwrap();
            Ok(1)
        }
    }

    fn pending_project(label: &str) -> TempDir {
        let project = TempDir::new(label);
        index_at(&project.path);
        std::fs::write(project.join("pending.rs"), "fn pending() {}\n").unwrap();
        project
    }

    #[test]
    fn tool_fresh_session_syncs_and_ends_with_fresh_checkpoint() {
        let project = pending_project("tool-fresh-session");
        tool_protocol::contracts::fresh_sync::done(&RecordingSync::default(), &pending_project("sync-contract").path,
            std::time::Duration::ZERO, Ok(1));
        let sync = RecordingSync::default();
        let tool = ProjectTool { name: "sample", definition, answer, worktree_notice: false };
        let call = wire_call(&project.path, &project.path, json!({"fresh": true}), &completed(&project.path));
        let slot = Mutex::new(None);
        let allowlist = Session::default();
        let session = SessionCall::new(&slot, true, &allowlist).with_fresh_sync(&sync);

        let result = tool.call_in_session(&call, &session).unwrap();

        assert!(!result.is_error);
        assert_eq!(*sync.0.lock().unwrap(), vec![project.path.clone()]);
        let last = result.content[0].text.lines().last().unwrap();
        assert!(last.starts_with("Checkpoint:"), "{last}");
        assert!(last.contains("fresh=yes"), "{last}");
    }

    #[test]
    fn tool_fresh_bare_call_reports_read_only() {
        let project = pending_project("tool-fresh-bare");
        let tool = ProjectTool { name: "sample", definition, answer, worktree_notice: false };
        let call = wire_call(&project.path, &project.path, json!({"fresh": true}), &completed(&project.path));

        let result = tool.call(&call).unwrap();

        assert!(!result.is_error);
        assert!(result.content[0].text.ends_with("Note: the index could not be synced (this session holds the index read-only); 1 file is pending, and this answer may not reflect them."), "{}", result.content[0].text);
    }

    #[test]
    fn tool_fresh_absent_in_session_does_not_sync_or_append_checkpoint() {
        let project = pending_project("tool-fresh-absent");
        let sync = RecordingSync::default();
        let tool = ProjectTool { name: "sample", definition, answer, worktree_notice: false };
        let mut call = wire_call(&project.path, &project.path, json!({}), &completed(&project.path));
        call.projects = std::sync::Arc::new(project_fake::Table);
        let slot = Mutex::new(None);
        let allowlist = Session::default();
        let session = SessionCall::new(&slot, true, &allowlist).with_fresh_sync(&sync);

        let result = tool.call_in_session(&call, &session).unwrap();

        assert!(!result.is_error);
        assert!(sync.0.lock().unwrap().is_empty());
        assert!(!result.content[0].text.contains("Checkpoint:"), "{}", result.content[0].text);
    }
}
