use serde_json::{json, Map, Value};

use tool_support_arguments::required_string::required_string;

fn args(value: Value) -> Map<String, Value> {
    let mut map = Map::new();
    map.insert("symbol".into(), value);
    map
}

fn refusal(map: &Map<String, Value>) -> String {
    let refused = required_string(map, "symbol").unwrap_err();
    assert!(refused.is_error);
    refused.content[0].text.clone()
}

#[test]
fn a_non_empty_string_is_given_back_untrimmed() {
    let map = args(json!(" run "));
    assert_eq!(required_string(&map, "symbol").unwrap(), " run ");
}

#[test]
fn absent_empty_and_non_strings_are_refused() {
    for map in [Map::new(), args(json!("")), args(json!(3)), args(json!(null))] {
        assert_eq!(refusal(&map), "Error: symbol must be a non-empty string");
    }
}

#[test]
fn an_overlong_string_is_refused_with_its_length() {
    let map = args(json!("é".repeat(10_001)));
    assert_eq!(refusal(&map), "Error: symbol exceeds maximum length of 10000 characters (got 10001)");
}

#[test]
fn utf16_limit_is_inclusive() {
    let value = "😀".repeat(5000);
    assert_eq!(required_string(&args(json!(value)), "symbol").unwrap(), value);
    assert_eq!(refusal(&args(json!(value + "a"))),
        "Error: symbol exceeds maximum length of 10000 characters (got 10001)");
}
