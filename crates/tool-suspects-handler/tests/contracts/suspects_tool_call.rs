use serde_json::json;
use tool_protocol::Tool;
use tool_support_registry::ProjectTool;
use tool_suspects_handler::handlers::suspects::{handle_suspects, suspects_definition, SuspectsTool};

#[test]
fn unit_b_tool_name_and_definition_include_checkpoint_properties() {
    let tool = SuspectsTool {
        project: ProjectTool {
            name: "suspects",
            definition: suspects_definition,
            answer: handle_suspects,
            worktree_notice: true,
        },
    };
    assert_eq!(tool.name(), "suspects");
    let mut expected = suspects_definition();
    let properties = expected["inputSchema"]["properties"].as_object_mut().unwrap();
    properties.insert("fresh".into(), json!({"type":"boolean", "description":"Wait (bounded) until the index matches the working tree, then answer; ends a successful answer with a Checkpoint line."}));
    properties.insert("checkpoint".into(), json!({"type":"boolean", "description":"End the answer with a Checkpoint line (git HEAD, hash of uncommitted changes, files the index has not caught up with) without waiting."}));
    assert_eq!(tool.definition(), expected);
}

mod sessions {
    use super::*;
    use ::tool_protocol::{SessionCall, ToolCall};
    use ::shared::test_support::TempDir;
    use std::path::PathBuf;
    use std::sync::Mutex;

    use project_fake::session::{restore_pending, RecordingSync};

    fn fresh_fixture() -> (TempDir, PathBuf, ToolCall, SuspectsTool, std::sync::Arc<project_fake::FakeProject>) {
        let tmp = TempDir::new("suspects-fresh-route");
        let root = tmp.path.clone();
        let (call, project) = project_fake::session::pending_call(&root, json!({"fresh":true}));
        let tool = SuspectsTool {
            project: ProjectTool {
                name: "suspects",
                definition: suspects_definition,
                answer: handle_suspects,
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
