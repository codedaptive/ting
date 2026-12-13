use serde_json::json;

use tool_protocol::Tool;
use shared::test_repo::init_repo;
use shared::test_support::TempDir;
use tool_explore_controller::{explore_definition, handle_explore};
use tool_explore_registry::explore_tool::ExploreTool;
use tool_support_registry::index_root_fixture_tests::{
    answer, index_at, open_table, sentinel_kept, sentinel_slot, wire_call, Form, FORMS,
};
use tool_support_registry::project_tool::ProjectTool;
pub(crate) fn explore() -> ExploreTool {
    ExploreTool {
        project: ProjectTool {
            name: "explore",
            definition: explore_definition,
            answer: handle_explore,
            worktree_notice: true,
        },
    }
}

mod integration {
    use super::*;
    use ::server_core_allowlist::allowlist::ToolAllowlist;
    use ::tool_protocol::{FreshSync, FreshSyncError, SessionCall, ToolCall};
    use std::path::{Path, PathBuf};
    use std::sync::Mutex;

    #[derive(Default)]
    struct RecordingSync(Mutex<Vec<PathBuf>>);

    impl FreshSync for RecordingSync {
        fn sync_now(&self, root: &Path) -> Result<usize, FreshSyncError> {
            self.0.lock().unwrap().push(root.to_path_buf());
            std::fs::remove_file(root.join("pending.rs")).unwrap();
            Ok(1)
        }
    }

    fn fresh_fixture() -> (TempDir, PathBuf, ToolCall, ExploreTool) {
        let tmp = TempDir::new("explore-fresh-route");
        let root = tmp.path.clone();
        index_at(&root, &[]);
        std::fs::write(root.join("pending.rs"), "fn pending() {}\n").unwrap();
        let call = wire_call(&root, &root, json!({"query": "needle", "fresh": true}), &open_table());
        (tmp, root, call, explore())
    }

    #[test]
    fn tool_fresh_route_session_syncs_index_root() {
        let (_tmp, root, call, tool) = fresh_fixture();
        tool_protocol::contracts::fresh_sync::done(&RecordingSync::default(), &fresh_fixture().1,
            std::time::Duration::ZERO, Ok(1));
        let sync = RecordingSync::default();
        let slot = Mutex::new(None);
        let allowlist = ToolAllowlist::default();
        let session = SessionCall::new(&slot, true, &allowlist).with_fresh_sync(&sync);

        let result = tool.call_in_session(&call, &session).unwrap();

        assert!(!result.is_error, "{}", result.content[0].text);
        assert_eq!(*sync.0.lock().unwrap(), vec![root]);
        let last = result.content[0].text.lines().last().unwrap();
        assert!(last.starts_with("Checkpoint:") && last.contains("fresh=yes"), "{last}");
    }

    #[test]
    fn tool_fresh_route_bare_call_reports_read_only() {
        let (_tmp, _root, call, tool) = fresh_fixture();

        let result = tool.call(&call).unwrap();

        assert!(!result.is_error, "{}", result.content[0].text);
        assert!(result.content[0].text.ends_with("Note: the index could not be synced (this session holds the index read-only); 1 file is pending, and this answer may not reflect them."), "{}", result.content[0].text);
    }
}

#[path = "explore_tool_call_roots.rs"]
mod roots;
