use cli_registry::tool_registry::orphans::{answer, handle_orphans};
use project_fake::{record, FakeProject};
use serde_json::json;
use tool_protocol::ToolResult;

#[test]
fn current_tree_queries_read_the_admitted_snapshot_and_live_source() {
    let files = [record("a.rs", shared_model::Language::Rust, "indexed", 0)];
    let rows = graph_data::StoreBatch { files: &files, ..Default::default() };
    let mut project = FakeProject::with_rows("/fixture", &rows).unwrap();
    project.put("a.rs", "edited");
    let args = json!({"hash": files[0].content_hash});
    let result = answer(|project, args, sync, store, io| {
        assert_eq!(project.root(), std::path::Path::new("/fixture"));
        assert!(sync.is_none());
        assert_eq!(store.indexed_hash("a.rs").unwrap().as_deref(), args["hash"].as_str());
        assert_eq!(store.indexed_hash("missing.rs").unwrap(), None);
        assert_eq!(io.source("a.rs").as_deref(), Some("edited"));
        assert_eq!(io.source("missing.rs"), None);
        assert_eq!(io.pre_image("a.rs"), None);
        ToolResult::text("answered")
    }, &project, args.as_object().unwrap(), None);
    assert_eq!(result, ToolResult::text("answered"));
}

#[test]
fn invalid_bases_return_guidance_without_opening_a_diff() {
    let project = FakeProject::new("/fixture");
    for (args, message) in [
        (json!({}), "✗ base is required:"),
        (json!({"base": 4}), "✗ base must be a git ref"),
    ] {
        let result = handle_orphans(&project, args.as_object().unwrap(), None);
        assert!(!result.is_error);
        assert!(result.content[0].text.starts_with(message));
    }
}
