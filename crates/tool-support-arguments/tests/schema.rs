use serde_json::json;
use tool_support_arguments::{project_path_property, read_only_annotations, OPEN_FAILURE_GUIDANCE};

#[test]
fn project_schema() {
    let property = project_path_property();
    assert_eq!(property["type"], "string");
    let words = property["description"].as_str().unwrap();
    assert!(words.contains("nearest .ccting/") && words.contains("git worktrees"));
    assert_eq!(read_only_annotations(), json!({
        "readOnlyHint": true, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false
    }));
    assert!(OPEN_FAILURE_GUIDANCE.starts_with("\nRetry the call once"));
    assert!(OPEN_FAILURE_GUIDANCE.ends_with("pass the message above on to the user."));
}
