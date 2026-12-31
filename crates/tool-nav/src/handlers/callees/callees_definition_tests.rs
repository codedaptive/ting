// codechi:test zut
use super::callees_definition::callees_definition;

#[test]
fn is_the_forks_definition() {
    let definition = callees_definition();
    assert_eq!(definition["name"], "callees");
    let properties = definition["inputSchema"]["properties"].as_object().unwrap();
    let names: Vec<&str> = properties.keys().map(String::as_str).collect();
    assert_eq!(names, ["symbol", "file", "limit", "projectPath"]);
    assert_eq!(properties["limit"]["default"], 20);
    assert_eq!(
        definition["inputSchema"]["required"],
        serde_json::json!(["symbol"])
    );
    assert_eq!(definition["annotations"]["readOnlyHint"], true);
}
