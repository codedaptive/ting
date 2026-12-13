use serde_json::{json, Value};
use server_core_tools::protocol::ToolRegistry;
use tool_protocol::{Tool, ToolCall, ToolResult};

struct Schema(&'static str, Value);

impl Tool for Schema {
    fn name(&self) -> &str {
        self.0
    }
    fn definition(&self) -> Value {
        json!({"name":"old", "inputSchema":self.1})
    }
    fn call(&self, _: &ToolCall) -> Result<ToolResult, String> {
        unreachable!()
    }
}

#[test]
fn listing_requires_project_path_once_without_altering_the_tool() {
    let mut registry = ToolRegistry::new();
    for (name, required) in [("a", None), ("b", Some("query")), ("c", Some("projectPath"))] {
        let mut schema = json!({"properties":{"projectPath":{"type":"string"}}});
        if let Some(key) = required {
            schema["required"] = json!([key]);
        }
        registry.register(Box::new(Schema(name, schema)));
    }
    registry.register(Box::new(Schema("d", json!({}))));
    let defs = registry.definitions();
    assert_eq!(defs[0]["inputSchema"]["required"], json!(["projectPath"]));
    assert_eq!(defs[1]["inputSchema"]["required"], json!(["query", "projectPath"]));
    assert_eq!(defs[2]["inputSchema"]["required"], json!(["projectPath"]));
    assert_eq!(defs[3]["inputSchema"], json!({}));
    assert_eq!(registry.get("b").unwrap().definition()["inputSchema"]["required"], json!(["query"]));
}

#[test]
fn replacement_keeps_the_registered_name_and_position() {
    let mut registry = ToolRegistry::new();
    for name in ["first", "second", "first"] {
        let order = registry.definitions().len();
        registry.register(Box::new(Schema(name, json!({"order":order}))));
    }
    let defs = registry.definitions();
    assert_eq!(defs.len(), 2);
    assert_eq!(defs[0]["name"], "first");
    assert_eq!(defs[0]["inputSchema"]["order"], 2);
    assert_eq!(defs[1]["name"], "second");
}

#[test]
fn listing_filters_in_registration_order() {
    struct Listing(&'static [&'static str]);

    impl tool_protocol::ToolListing for Listing {
        fn is_listed(&self, name: &str) -> bool {
            self.0.contains(&name)
        }
    }
    let mut registry = ToolRegistry::new();
    for name in ["node", "explore", "grep"] {
        let schema = json!({"properties":{"projectPath":{}}, "required":"malformed"});
        registry.register(Box::new(Schema(name, schema)));
    }
    tool_protocol::contracts::tool(registry.get("node").unwrap());
    tool_protocol::contracts::tool_listing(&Listing(&["explore"]), &["explore"]);
    let defaults = registry.listed_definitions(&Listing(&["explore"]));
    assert_eq!(defaults.len(), 1);
    assert_eq!(defaults[0]["name"], "explore");
    let listed = registry.listed_definitions(&Listing(&["grep", "Explore", "node"]));
    assert_eq!(listed.len(), 2);
    assert_eq!(listed[0]["name"], "node");
    assert_eq!(listed[1]["name"], "grep");
    assert_eq!(listed[0]["inputSchema"]["required"], "malformed");
    assert!(registry.get("Node").is_none());
}
