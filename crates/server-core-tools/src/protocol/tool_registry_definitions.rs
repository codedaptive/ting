//! `ToolRegistry::definitions`: every tool's definition as `tools/list` shows it, before the allowlist.

use super::ToolRegistry;
use crate::allowlist::ToolAllowlist;
use serde_json::Value;

impl ToolRegistry {
    /// Every tool's definition in registration order, with `projectPath` marked required. The server has no
    /// default project, so every call must carry one, and a schema's `required` list is the channel clients
    /// surface and often validate (the fork's `withRequiredProjectPath`). A schema whose properties have
    /// `projectPath` gains it at the end of its `required` list (created when absent); a schema without the
    /// property, or already requiring it, is listed as the tool gave it. Each definition's `name` is the name the
    /// tool is registered and called by (`Tool::name`), so a client calls a tool by the name it is shown. Each
    /// definition is a fresh value, so listing never changes a tool.
    pub fn definitions(&self) -> Vec<Value> {
        self.tools
            .iter()
            .map(|t| with_registered_name(with_required_project_path(t.definition()), t.name()))
            .collect()
    }
}

fn with_registered_name(mut definition: Value, name: &str) -> Value {
    if let Some(object) = definition.as_object_mut() {
        object.insert("name".to_string(), Value::String(name.to_string()));
    }
    definition
}

fn with_required_project_path(mut definition: Value) -> Value {
    let Some(schema) = definition.get_mut("inputSchema").and_then(Value::as_object_mut) else {
        return definition;
    };
    let has_property = schema.get("properties").and_then(|p| p.get("projectPath")).is_some();
    if !has_property {
        return definition;
    }
    let required = schema.entry("required").or_insert_with(|| Value::Array(Vec::new()));
    if let Some(list) = required.as_array_mut() {
        if !list.iter().any(|r| r == "projectPath") {
            list.push(Value::String("projectPath".to_string()));
        }
    }
    definition
}

impl ToolRegistry {
    /// `definitions` (registration order, `projectPath` required) of the tools `allowlist` lists: the ones it
    /// names, or the default surface when it names none. A tool left out is absent from the list, not merely
    /// refused when called.
    pub fn listed_definitions(&self, allowlist: &ToolAllowlist) -> Vec<Value> {
        self.tools
            .iter()
            .zip(self.definitions())
            .filter(|(tool, _)| allowlist.is_listed(tool.name()))
            .map(|(_, definition)| definition)
            .collect()
    }
}
