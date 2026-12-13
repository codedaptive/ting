//! `callees_definition`: the MCP definition of `callees`.

use serde_json::{json, Value};

use ::tool_support::handlers::project_path_property::project_path_property;
use ::tool_support::handlers::read_only_annotations::read_only_annotations;

/// The fork's entry in its `tools` list, word for word: name, description, the input schema (`symbol`, `file`,
/// `limit`, `projectPath`, in the fork's order, `symbol` required) and the read-only annotations.
pub fn callees_definition() -> Value {
    json!({
        "name": "callees",
        "description": "List functions that <symbol> calls. For the full flow, use explore.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "symbol": {
                    "type": "string",
                    "description": "Name of the function, method, or class to find callees for",
                },
                "file": {
                    "type": "string",
                    "description": "Narrow to the definition in this file (path or suffix) when several same-named symbols exist",
                },
                "limit": {
                    "type": "number",
                    "description": "Maximum number of callees to return (default: 20)",
                    "default": 20,
                },
                "projectPath": project_path_property(),
            },
            "required": ["symbol"],
        },
        "annotations": read_only_annotations(),
    })
}
