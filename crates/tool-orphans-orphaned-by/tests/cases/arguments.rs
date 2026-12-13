use serde_json::json;
use shared::test_support::TempDir;
use store::{location::database_path, Store};
use tool_orphans_orphaned_by::answer_orphaned_by;
use tool_support::project::IndexedProject;

#[test]
fn invalid_symbol_lists_are_errors_and_other_formats_get_guidance_before_lookup() {
    let temp = TempDir::new("orphaned-by-arguments");
    let root = temp.join("project");
    std::fs::create_dir_all(&root).unwrap();
    Store::open_writer(&database_path(&root)).unwrap().close().unwrap();
    let project = IndexedProject::open(&root).unwrap();
    let refused = "Error: symbols must be a non-empty array of strings";
    for (args, error, message) in [
        (json!({}), true, refused),
        (json!({"symbols": []}), true, refused),
        (json!({"symbols": "a"}), true, refused),
        (json!({"symbols": ["a", 1]}), true, refused),
        (json!({"symbols": ["a"], "format": "text"}), false, "✗ format must be json, got \"text\""),
        (json!({"symbols": ["a"], "format": 1}), false, "✗ format must be json."),
    ] {
        let result = answer_orphaned_by(&project, args.as_object().unwrap(), None);
        assert_eq!(result.is_error, error, "{args}");
        assert_eq!(result.content[0].text, message, "{args}");
    }
}
