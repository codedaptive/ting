//! `status_definition`: the MCP definition of `status`.

use serde_json::{json, Value};

use ::tool_support::handlers::project_path_property::project_path_property;
use ::tool_support::handlers::read_only_annotations::read_only_annotations;

/// The fork's entry in its `tools` list, word for word: name, description, an input schema of `projectPath` alone
/// (the server marks it required) and the read-only annotations. The `fresh` and `checkpoint` properties the fork
/// adds to every tool it lists are not here: `ProjectTool::definition` adds them to the served schema.
pub fn status_definition() -> Value {
    json!({
        "name": "status",
        "description": "Index health check: files, nodes, edges, last indexed time, and added/modified/removed counts. Skip unless debugging.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "projectPath": project_path_property(),
            },
        },
        "annotations": read_only_annotations(),
    })
}
