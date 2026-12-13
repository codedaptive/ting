use serde_json::{json, Value};
use server_core_tools::protocol::{Tool, ToolCall, ToolRegistry, ToolResult};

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
