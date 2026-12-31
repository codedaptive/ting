// codechi:test zit
use super::fake_tool::{echo, FailingTool};
use super::{Tool, ToolCall, ToolRegistry, ToolResult};
use serde_json::{json, Value};

/// A tool whose schema already requires projectPath, or has projectPath but no required list.
struct SchemaTool(Value);

impl Tool for SchemaTool {
    fn name(&self) -> &str {
        self.0["name"].as_str().unwrap()
    }
    fn definition(&self) -> Value {
        self.0.clone()
    }
    fn call(&self, _: &ToolCall) -> Result<ToolResult, String> {
        Ok(ToolResult::text(""))
    }
}

#[test]
fn project_path_is_appended_to_the_tools_own_required_list() {
    let mut registry = ToolRegistry::new();
    registry.register(echo("explore"));
    let defs = registry.definitions();
    assert_eq!(
        defs[0]["inputSchema"]["required"],
        json!(["query", "projectPath"])
    );
    assert_eq!(defs[0]["annotations"], json!({"readOnlyHint": true}));
}

#[test]
fn a_schema_with_project_path_and_no_required_list_gains_one() {
    let mut registry = ToolRegistry::new();
    let def = json!({"name": "status", "description": "s", "inputSchema": {"type": "object", "properties": {"projectPath": {"type": "string", "description": "p"}}}});
    registry.register(Box::new(SchemaTool(def)));
    assert_eq!(
        registry.definitions()[0]["inputSchema"]["required"],
        json!(["projectPath"])
    );
}

#[test]
fn a_schema_that_already_requires_it_or_lacks_it_is_untouched() {
    let mut registry = ToolRegistry::new();
    let already = json!({"name": "node", "description": "n", "inputSchema": {"type": "object", "properties": {"projectPath": {"type": "string", "description": "p"}}, "required": ["projectPath", "symbol"]}});
    registry.register(Box::new(SchemaTool(already.clone())));
    registry.register(Box::new(FailingTool));
    let defs = registry.definitions();
    assert_eq!(defs[0], already);
    assert_eq!(defs[1], FailingTool.definition());
}

#[test]
fn listing_never_changes_the_tools_own_definition() {
    let mut registry = ToolRegistry::new();
    registry.register(echo("explore"));
    let _ = registry.definitions();
    let again = registry.definitions();
    assert_eq!(
        again[0]["inputSchema"]["required"],
        json!(["query", "projectPath"])
    );
    assert_eq!(
        registry.get("explore").unwrap().definition()["inputSchema"]["required"],
        json!(["query"])
    );
}

/// A tool registered as `explore` whose own definition names it `deep_explore`.
struct RenamedTool;

impl Tool for RenamedTool {
    fn name(&self) -> &str {
        "explore"
    }
    fn definition(&self) -> Value {
        json!({"name": "deep_explore", "description": "e", "inputSchema": {"type": "object", "properties": {}}})
    }
    fn call(&self, _: &ToolCall) -> Result<ToolResult, String> {
        Ok(ToolResult::text(""))
    }
}

#[test]
fn a_tool_is_listed_under_the_name_it_is_registered_and_called_by() {
    let mut registry = ToolRegistry::new();
    registry.register(Box::new(RenamedTool));
    assert_eq!(registry.definitions()[0]["name"], json!("explore"));
}
