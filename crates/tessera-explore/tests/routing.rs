use serde_json::json;

use shared::test_repo::init_repo;
use shared::test_support::TempDir;
use tool_support_registry::index_root_fixture_tests::{
    answer, index_at, open_table, sentinel_kept, sentinel_slot, wire_call, Form, FORMS,
};
use project_fake::session::{remove_pending, Listing, RecordingSync};
use tool_protocol::{SessionCall, ToolCall};
use std::path::PathBuf;
use std::sync::Mutex;

fn fresh_fixture() -> (TempDir, PathBuf, ToolCall) {
    let tmp = TempDir::new("explore-fresh-route");
    let root = tmp.path.clone();
    index_at(&root, &[]);
    std::fs::write(root.join("pending.rs"), "fn pending() {}\n").unwrap();
    let call = wire_call(&root, &root, json!({"query": "needle", "fresh": true}), &open_table());
    (tmp, root, call)
}

#[test]
fn tool_fresh_route_session_syncs_index_root() {
    let (_tmp, root, call) = fresh_fixture();
    let registry = cli_registry::tool_registry();
    let tool = registry.get("explore").unwrap();
    let sync = RecordingSync::new(remove_pending);
    let slot = Mutex::new(None);
    let allowlist = Listing(&["node"]);
    let session = SessionCall::new(&slot, true, &allowlist).with_fresh_sync(&sync);

    let result = tool.call_in_session(&call, &session).unwrap();

    assert!(!result.is_error, "{}", result.content[0].text);
    assert_eq!(*sync.roots.lock().unwrap(), vec![root]);
    let last = result.content[0].text.lines().last().unwrap();
    assert!(last.starts_with("Checkpoint:") && last.contains("fresh=yes"), "{last}");
}

#[test]
fn tool_fresh_route_bare_call_reports_read_only() {
    let (_tmp, _root, call) = fresh_fixture();
    let registry = cli_registry::tool_registry();
    let tool = registry.get("explore").unwrap();

    let result = tool.call(&call).unwrap();

    assert!(!result.is_error, "{}", result.content[0].text);
    assert!(result.content[0].text.ends_with("Note: the index could not be synced (this session holds the index read-only); 1 file is pending, and this answer may not reflect them."), "{}", result.content[0].text);
}

#[path = "cases/explore_tool_call_roots.rs"]
mod roots;
