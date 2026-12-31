// codechi:test zit
use super::fake_tool::echo;
use super::ToolRegistry;
use crate::allowlist::ToolAllowlist;
use serde_json::{json, Value};

fn registry() -> ToolRegistry {
    let mut registry = ToolRegistry::new();
    for name in ["explore", "node", "my_tool"] {
        registry.register(echo(name));
    }
    registry
}

fn names(defs: &[Value]) -> Vec<Value> {
    defs.iter().map(|d| d["name"].clone()).collect()
}

#[test]
fn no_allowlist_lists_the_default_surface_with_project_path_required() {
    let defs = registry().listed_definitions(&ToolAllowlist::untold(None));
    assert_eq!(names(&defs), [json!("explore")]);
    assert_eq!(
        defs[0]["inputSchema"]["required"],
        json!(["query", "projectPath"])
    );
}

#[test]
fn an_allowlist_lists_its_tools_in_registration_order() {
    let defs = registry().listed_definitions(&ToolAllowlist::told("my_tool, node"));
    assert_eq!(names(&defs), [json!("node"), json!("my_tool")]);
    assert_eq!(
        defs[1]["inputSchema"]["required"],
        json!(["query", "projectPath"])
    );
}
