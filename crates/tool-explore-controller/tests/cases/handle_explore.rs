use serde_json::{json, Map, Value};

use project_fake::FakeProject;

use tool_explore_controller::handle_explore::handle_explore;

fn args(value: Value) -> Map<String, Value> {
    match value {
        Value::Object(args) => args,
        _ => panic!("not an object"),
    }
}

#[test]
fn a_missing_query_is_refused_as_a_required_argument() {
    let project = FakeProject::new("/fixture");
    let result = handle_explore(&project, &Map::new(), None);
    assert!(result.is_error);
    assert_eq!(result.content[0].text, "Error: query must be a non-empty string");
}

#[test]
fn a_query_that_is_not_text_is_refused_the_same_way() {
    let project = FakeProject::new("/fixture");
    let result = handle_explore(&project, &args(json!({"query": 5})), None);
    assert!(result.is_error);
    assert_eq!(result.content[0].text, "Error: query must be a non-empty string");
}
