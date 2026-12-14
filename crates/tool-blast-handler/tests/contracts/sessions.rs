use ::tool_protocol::{SessionCall, Tool, ToolCall};
use ::shared::test_support::TempDir;
use tool_support_registry::ProjectTool;
use serde_json::json;
use std::sync::Mutex;
use tool_blast_handler::handlers::blast::{blast_definition, handle_blast, BlastTool};

mod sessions {
    use super::*;
    use ::shared::test_repo::git;
    use std::path::PathBuf;

    use project_fake::session::{restore_pending, RecordingSync};

    fn fresh_fixture() -> (TempDir, PathBuf, ToolCall, BlastTool, std::sync::Arc<project_fake::FakeProject>) {
        let tmp = TempDir::new("blast-fresh-route");
        let root = tmp.path.clone();
        git(&root, &["init", "-q"]);
        git(&root, &["commit", "--allow-empty", "-q", "-m", "init"]);
        let (call, project) = project_fake::session::pending_call(&root, json!({"base":"HEAD","fresh":true}));
        let tool = BlastTool {
            project: ProjectTool {
                name: "blast",
                definition: blast_definition,
                answer: handle_blast,
                worktree_notice: true,
            },
        };
        (tmp, root, call, tool, project)
    }

    #[test]
    fn rit_tool_fresh_route_session_syncs_index_root() {
        let (_tmp, root, call, tool, project) = fresh_fixture();
        let schema = tool.definition();
        for key in ["fresh", "checkpoint"] {
            assert_eq!(schema["inputSchema"]["properties"][key]["type"], "boolean");
        }
        tool_protocol::contracts::tool(&tool);
        let sync = RecordingSync::new(restore_pending(&project));
        let slot = Mutex::new(None);
        let allowlist = project_fake::session::Listing::default();
        let session = SessionCall::new(&slot, true, &allowlist).with_cli_index_root(&root).with_fresh_sync(&sync);

        let result = tool.call_in_session(&call, &session).unwrap();

        assert!(!result.is_error, "{}", result.content[0].text);
        assert_eq!(*sync.roots.lock().unwrap(), vec![root]);
        let last = result.content[0].text.lines().last().unwrap();
        assert!(last.starts_with("Checkpoint:") && last.contains("fresh=yes"), "{last}");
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

#[test]
fn bare_call_with_no_index_does_not_open_a_project() {
    use root_api::RepoAnchor;
    use tool_protocol::{ToolCall};
    use std::sync::Arc;
    let dir = shared::test_support::TempDir::new("blast-no-index");
    let root = dir.path.clone();
    let projects = Arc::new(project_fake::Table::default());
    let call = ToolCall {
        project_path: root.clone(),
        focus: vec![],
        args: json!({}).as_object().unwrap().clone(),
        anchor: RepoAnchor { launch_dir: root.clone(), root: root.clone(), common_dir: None },
        projects: projects.clone(),
    };
    let tool = BlastTool {
        project: ProjectTool {
            name: "blast",
            definition: blast_definition,
            answer: handle_blast,
            worktree_notice: true,
        },
    };
    let result = tool.call(&call).unwrap();
    assert!(result.content[0].text.starts_with(&format!("The project at {} isn't indexed", root.display())));
    assert!(projects.opens.lock().unwrap().is_empty());
}
