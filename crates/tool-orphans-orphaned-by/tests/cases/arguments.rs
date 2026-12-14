use tool_orphans_fake::{FakeIo, FakeStore};
use serde_json::json;
use project_fake::FakeProject;
use tool_orphans_orphaned_by::answer_orphaned_by;

#[test]
fn invalid_symbol_lists_are_errors_and_other_formats_get_guidance_before_lookup() {
    let project = FakeProject::new("/fixture");
    let refused = "Error: symbols must be a non-empty array of strings";
    for (args, error, message) in [
        (json!({}), true, refused),
        (json!({"symbols": []}), true, refused),
        (json!({"symbols": "a"}), true, refused),
        (json!({"symbols": ["a", 1]}), true, refused),
        (json!({"symbols": ["a"], "format": "text"}), false, "✗ format must be json, got \"text\""),
        (json!({"symbols": ["a"], "format": 1}), false, "✗ format must be json."),
    ] {
        let result = answer_orphaned_by(&project, args.as_object().unwrap(), None, &FakeStore::default(), &FakeIo::default());
        assert_eq!(result.is_error, error, "{args}");
        assert_eq!(result.content[0].text, message, "{args}");
    }
}

#[test]
fn first_unknown_symbol_stops_the_set_lookup() {
    let project = FakeProject::new("/fixture");
    let args = json!({"symbols": ["first", "second"]});
    let answer = answer_orphaned_by(&project, args.as_object().unwrap(), None, &FakeStore::default(), &FakeIo::default());
    let body: serde_json::Value = serde_json::from_str(&answer.content[0].text).unwrap();
    assert_eq!(body["not_found"], "No symbol named \"first\" in the index.");
    assert!(body.get("indexState").is_some());
    assert!(body.get("orphaned").is_none());
}
