use ::tool_protocol::{Tool, ToolResult};
use graph_data::WorktreeIndexMismatch;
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
    use crate::admission::wire_call;
    use project_fake::{Table, session::{pending_project, RecordingSync}};
    use tool_protocol::SessionCall;
    use std::path::Path;
    use std::sync::{Arc, Mutex};

    fn fixture(args: Value) -> (tool_protocol::ToolCall, Arc<project_fake::FakeProject>) {
        // Admission validates the directory itself. All indexed rows and source bytes are in memory.
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let project = pending_project(root);
        let mut table = Table::default();
        table.insert(project.clone(), None);
        (wire_call(root, root, args, &Arc::new(table)), project)
    }

    #[test]
    fn tool_fresh_session_syncs_and_ends_with_fresh_checkpoint() {
        let (call, project) = fixture(json!({"fresh": true}));
        let sync = RecordingSync::new(|root| {
            project.sources.overwrite(&root.join("pending.rs"), "", 2).unwrap();
            Ok(1)
        });
        let tool = ProjectTool { name: "sample", definition, answer, worktree_notice: false };
        let slot = Mutex::new(None);
        let allowlist = Table::default();
        let session = SessionCall::new(&slot, true, &allowlist).with_fresh_sync(&sync);

        let result = tool.call_in_session(&call, &session).unwrap();

        assert!(!result.is_error, "{result:?}");
        assert_eq!(*sync.roots.lock().unwrap(), vec![project.root.clone()]);
        let last = result.content[0].text.lines().last().unwrap();
        assert!(last.starts_with("Checkpoint:"), "{last}");
        assert!(last.contains("fresh=yes"), "{last}");
    }

    #[test]
    fn tool_fresh_bare_call_reports_read_only() {
        let (call, _) = fixture(json!({"fresh": true}));
        let tool = ProjectTool { name: "sample", definition, answer, worktree_notice: false };

        let result = tool.call(&call).unwrap();

        assert!(!result.is_error, "{result:?}");
        assert!(result.content[0].text.ends_with("Note: the index could not be synced (this session holds the index read-only); 1 file is pending, and this answer may not reflect them."), "{}", result.content[0].text);
    }

    #[test]
    fn tool_fresh_absent_in_session_does_not_sync_or_append_checkpoint() {
        let (call, _) = fixture(json!({}));
        let sync = RecordingSync::new(|_| panic!("unexpected sync"));
        let tool = ProjectTool { name: "sample", definition, answer, worktree_notice: false };
        let slot = Mutex::new(None);
        let allowlist = Table::default();
        let session = SessionCall::new(&slot, true, &allowlist).with_fresh_sync(&sync);

        let result = tool.call_in_session(&call, &session).unwrap();

        assert!(!result.is_error, "{result:?}");
        assert!(sync.roots.lock().unwrap().is_empty());
        assert!(!result.content[0].text.contains("Checkpoint:"), "{}", result.content[0].text);
    }
}
