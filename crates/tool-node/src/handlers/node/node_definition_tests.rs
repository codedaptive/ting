// codechi:test rit
use super::node_definition::node_definition;
use ::tool_support::tokens_saved::TOKENS_SAVED_HELP;

#[test]
fn is_the_forks_definition() {
    let definition = node_definition();
    assert_eq!(definition["name"], "node");
    let properties = definition["inputSchema"]["properties"].as_object().unwrap();
    let names: Vec<&str> = properties.keys().map(String::as_str).collect();
    assert_eq!(
        names,
        [
            "symbol",
            "includeCode",
            "file",
            "offset",
            "limit",
            "symbolsOnly",
            "line",
            "projectPath"
        ]
    );
    assert_eq!(definition["inputSchema"]["required"], serde_json::json!([]));
    let description = definition["description"].as_str().unwrap();
    assert!(description
        .contains("exactly the shape Read gives you (`<n>\\t<line>`, safe to Edit from)"));
    assert!(description.contains(TOKENS_SAVED_HELP), "{description}");
}
