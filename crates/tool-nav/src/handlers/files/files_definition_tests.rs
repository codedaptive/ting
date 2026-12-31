// codechi:test rit
use super::files_definition::files_definition;

#[test]
fn is_the_forks_definition_with_its_properties_in_order() {
    let definition = files_definition();
    assert_eq!(definition["name"], "files");
    assert_eq!(
        definition["description"],
        "Indexed file tree with language + symbol counts. Faster than Glob for project layout."
    );
    let properties: Vec<&String> = definition["inputSchema"]["properties"]
        .as_object()
        .unwrap()
        .keys()
        .collect();
    assert_eq!(
        properties,
        [
            "path",
            "pattern",
            "format",
            "includeMetadata",
            "maxDepth",
            "projectPath"
        ]
    );
    assert_eq!(
        definition["inputSchema"]["properties"]["format"]["enum"],
        serde_json::json!(["tree", "flat", "grouped"])
    );
    assert!(definition["inputSchema"].get("required").is_none());
    assert_eq!(definition["annotations"]["readOnlyHint"], true);
}
