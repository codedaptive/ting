// codechi:test rit
use super::impact_definition::impact_definition;

#[test]
fn is_the_forks_definition() {
    let definition = impact_definition();
    assert_eq!(definition["name"], "impact");
    let description = definition["description"].as_str().unwrap();
    assert!(description.contains("Confidence ranks how an edge was bound; it is not a probability."));
    let properties = definition["inputSchema"]["properties"].as_object().unwrap();
    let names: Vec<&str> = properties.keys().map(String::as_str).collect();
    assert_eq!(names, ["symbol", "file", "depth", "format", "projectPath"]);
    assert_eq!(properties["depth"]["default"], 2);
    assert_eq!(properties["format"]["type"], "string");
    assert_eq!(properties["format"]["enum"], serde_json::json!(["text", "json"]));
    assert_eq!(
        definition["inputSchema"]["required"],
        serde_json::json!(["symbol"])
    );
}
