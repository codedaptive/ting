// codechi:test zit
use super::fake_tool::{echo, FailingTool};
use super::ToolRegistry;
use serde_json::json;

#[test]
fn tools_are_listed_in_registration_order() {
    let mut registry = ToolRegistry::new();
    registry.register(echo("b"));
    registry.register(echo("a"));
    let names: Vec<_> = registry
        .definitions()
        .iter()
        .map(|d| d["name"].clone())
        .collect();
    assert_eq!(names, vec![json!("b"), json!("a")]);
}

#[test]
fn a_second_tool_with_a_registered_name_replaces_the_first_in_place() {
    let mut registry = ToolRegistry::new();
    registry.register(echo("fail"));
    registry.register(echo("x"));
    registry.register(Box::new(FailingTool));
    let defs = registry.definitions();
    assert_eq!(defs.len(), 2);
    assert_eq!(defs[0]["description"], json!("Fails."));
    assert_eq!(defs[1]["name"], json!("x"));
}
