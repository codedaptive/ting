use crate::index_root_fixture_tests::*;
use serde_json::json;
use shared::test_support::TempDir;
use tool_protocol::{Projects, SessionCall, Tool, ToolCall, ToolResult};

struct Echo;

impl Tool for Echo {
    fn name(&self) -> &str { "echo" }
    fn definition(&self) -> serde_json::Value { json!({"name": self.name(), "inputSchema": {"type": "object"}}) }
    fn call(&self, _: &ToolCall) -> Result<ToolResult, String> { Ok(ToolResult::text("bare")) }
    fn call_in_session(&self, _: &ToolCall, session: &SessionCall<'_>) -> Result<ToolResult, String> {
        Ok(ToolResult::text(session.has_builder.to_string()))
    }
}

#[test]
fn indexed_call_and_session_forms() {
    tool_protocol::contracts::tool(&Echo);
    let dir = TempDir::new("fixture-forms");
    let root = dir.path.canonicalize().unwrap();
    index_at(&root, &["a.rs", "b.rs"]);
    let table = open_table();
    let handle = table.open(&root).unwrap();
    assert_eq!(handle.graph().all_files().unwrap().len(), 2);
    assert_eq!(handle.graph().completion().unwrap(), graph_data::IndexCompletion::Complete);
    let child = root.join("sub");
    let call = wire_call(&child, &root, json!({"hasBuilder": true, "path": "a.rs"}), &table);
    assert_eq!(call.project_path, child);
    assert_eq!(call.anchor.root, root);
    assert_eq!(call.args, *json!({"hasBuilder": true, "path": "a.rs"}).as_object().unwrap());
    let slot = sentinel_slot();
    for (form, expected) in FORMS.into_iter().zip(["bare", "false", "true"]) {
        assert_eq!(answer(&Echo, form, &call, &slot).content[0].text, expected);
        assert!(sentinel_kept(&slot));
    }
    slot.lock().unwrap().take();
    assert!(!sentinel_kept(&slot));
}
