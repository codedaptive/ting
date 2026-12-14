use tool_grep_handler::{grep_definition, GrepTool};
use tool_grep_query::handle_grep;
use ::tool_protocol::SessionCall;
use ::tool_protocol::Tool;
use ::tool_protocol::ToolCall;

use ::shared::test_support::TempDir;
use tool_support_registry::ProjectTool;
use serde_json::json;
use std::sync::Mutex;

mod sessions {
    use super::*;
    use std::path::PathBuf;

    use project_fake::session::{restore_pending, RecordingSync};

    fn fresh_fixture() -> (TempDir, PathBuf, ToolCall, GrepTool, std::sync::Arc<project_fake::FakeProject>) {
        let tmp = TempDir::new("grep-fresh-route");
        let root = tmp.path.clone();
        let (call, project) = project_fake::session::pending_call(&root, json!({"pattern":"needle","fresh":true}));
        let tool = GrepTool {
            project: ProjectTool {
                name: "grep",
                definition: grep_definition,
                answer: handle_grep,
                worktree_notice: true,
            },
        };
        (tmp, root, call, tool, project)
    }

    #[test]
    fn rit_tool_fresh_route_session_syncs_index_root() {
        let (_tmp, root, call, tool, project) = fresh_fixture();
        tool_protocol::contracts::tool(&tool);
        let sync = RecordingSync::new(restore_pending(&project));
        let slot = Mutex::new(None);
        let allowlist = project_fake::session::Listing::default();
        let session = SessionCall::new(&slot, true, &allowlist).with_cli_index_root(&root).with_fresh_sync(&sync);

        let result = tool.call_in_session(&call, &session).unwrap();

        assert!(!result.is_error, "{}", result.content[0].text);
        assert_eq!(*sync.roots.lock().unwrap(), vec![root]);
        let last = result.content[0].text.lines().last().unwrap();
        assert!(
            last.starts_with("Checkpoint:") && last.contains("fresh=yes"),
            "{last}"
        );
    }

    #[test]
    fn read_only_session_reports_pending_file() {
        let (_tmp, root, call, tool, _) = fresh_fixture();

        let slot = Mutex::new(None);
        let listing = project_fake::session::Listing::default();
        let session = SessionCall::new(&slot, false, &listing).with_cli_index_root(&root);
        let result = tool.call_in_session(&call, &session).unwrap();

        assert!(!result.is_error, "{}", result.content[0].text);
        assert!(result.content[0].text.ends_with("Note: the index could not be synced (this session holds the index read-only); 1 file is pending, and this answer may not reflect them."), "{}", result.content[0].text);
    }
}
