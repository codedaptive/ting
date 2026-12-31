// codechi:test rit
use serde_json::{json, Map, Value};

use ::shared::Language;
use ::tool_support::project::test_project::TestProject;

use super::handle_explore::handle_explore;

fn args(value: Value) -> Map<String, Value> {
    match value {
        Value::Object(args) => args,
        _ => panic!("not an object"),
    }
}

#[test]
fn a_missing_query_is_refused_as_a_required_argument() {
    let project = TestProject::new(
        "explore-no-query",
        &[("src/a.ts", Language::Typescript, 2)],
        false,
    );
    let result = handle_explore(&project.open(), &Map::new(), None);
    assert!(result.is_error);
    assert_eq!(
        result.content[0].text,
        "Error: query must be a non-empty string"
    );
}

#[test]
fn a_query_that_is_not_text_is_refused_the_same_way() {
    let project = TestProject::new(
        "explore-number-query",
        &[("src/a.ts", Language::Typescript, 2)],
        false,
    );
    let result = handle_explore(&project.open(), &args(json!({"query": 5})), None);
    assert!(result.is_error);
    assert_eq!(
        result.content[0].text,
        "Error: query must be a non-empty string"
    );
}
