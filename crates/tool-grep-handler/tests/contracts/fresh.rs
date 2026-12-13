use tool_grep_handler::{grep_definition, GrepTool, handle_grep};
use ::server_core_allowlist::allowlist::ToolAllowlist;
use ::tool_protocol::RepoAnchor;
use ::server_core_projects::projects::OpenProjects;
use ::server_core_projects::projects::ProjectOpener;
use ::tool_protocol::SessionCall;
use ::tool_protocol::Tool;
use ::tool_protocol::ToolCall;

use ::shared::test_support::TempDir;
use ::store::location::database_path;
use ::store::Store;
use ::tool_support::project::open_indexed_project;
use ::tool_support::registry::ProjectTool;
use serde_json::json;
use std::sync::{Arc, Mutex};

mod integration {
    use super::*;
    use ::tool_protocol::{FreshSync, FreshSyncError};
    use ::store::StoreBatch;
    use std::path::{Path, PathBuf};

    #[derive(Default)]
    struct RecordingSync(Mutex<Vec<PathBuf>>);

    impl FreshSync for RecordingSync {
        fn sync_now(&self, root: &Path) -> Result<usize, FreshSyncError> {
            self.0.lock().unwrap().push(root.to_path_buf());
            std::fs::remove_file(root.join("pending.rs")).unwrap();
            Ok(1)
        }
    }

    fn fresh_fixture() -> (TempDir, PathBuf, ToolCall, GrepTool) {
        let tmp = TempDir::new("grep-fresh-route");
        let root = tmp.path.clone();
        let writer = Store::open_writer(&database_path(&root)).unwrap();
        writer.finish_index_job(&StoreBatch::default(), &[], 1_000).unwrap();
        writer.close().unwrap();
        std::fs::write(root.join("pending.rs"), "fn pending() {}\n").unwrap();
        let opener: ProjectOpener = Arc::new(open_indexed_project);
        let call = ToolCall {
            project_path: root.clone(),
            focus: vec![],
            args: json!({"pattern": "needle", "fresh": true})
                .as_object()
                .unwrap()
                .clone(),
            anchor: RepoAnchor {
                launch_dir: root.clone(),
                root: root.clone(),
                common_dir: None,
            },
            projects: Arc::new(OpenProjects::new(opener, None)),
        };
        let tool = GrepTool {
            project: ProjectTool {
                name: "grep",
                definition: grep_definition,
                answer: handle_grep,
                worktree_notice: true,
            },
        };
        (tmp, root, call, tool)
    }

    #[test]
    fn rit_tool_fresh_route_session_syncs_index_root() {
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
        assert!(
            last.starts_with("Checkpoint:") && last.contains("fresh=yes"),
            "{last}"
        );
    }

    #[test]
    fn rit_tool_fresh_route_bare_call_reports_read_only() {
        let (_tmp, _root, call, tool) = fresh_fixture();

        let result = tool.call(&call).unwrap();

        assert!(!result.is_error, "{}", result.content[0].text);
        assert!(result.content[0].text.ends_with("Note: the index could not be synced (this session holds the index read-only); 1 file is pending, and this answer may not reflect them."), "{}", result.content[0].text);
    }
}
