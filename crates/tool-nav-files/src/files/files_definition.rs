//! `files_definition`: the MCP definition of `files`.

use serde_json::{json, Value};

use ::tool_support::handlers::project_path_property::project_path_property;
use ::tool_support::handlers::read_only_annotations::read_only_annotations;

/// The fork's entry in its `tools` list, word for word: name, description, the input schema (`path`, `pattern`,
/// `format`, `includeMetadata`, `maxDepth`, `projectPath`, in the fork's order; the server marks `projectPath`
/// required) and the read-only annotations. The `fresh` and `checkpoint` properties the fork adds to every tool it
/// lists are not here: `ProjectTool::definition` adds them to the served schema.
pub fn files_definition() -> Value {
    json!({
        "name": "files",
        "description": "Indexed file tree with language + symbol counts. Faster than Glob for project layout.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "path": {
                    "type": "string",
                    "description": "Filter to files under this directory path (e.g., \"src/components\"). Returns all files if not specified.",
                },
                "pattern": {
                    "type": "string",
                    "description": "Filter files matching this glob pattern (e.g., \"*.tsx\", \"**/*.test.ts\")",
                },
                "format": {
                    "type": "string",
                    "description": "Output format: \"tree\" (hierarchical, default), \"flat\" (simple list), \"grouped\" (by language)",
                    "enum": ["tree", "flat", "grouped"],
                    "default": "tree",
                },
                "includeMetadata": {
                    "type": "boolean",
                    "description": "Include file metadata like language and symbol count (default: true)",
                    "default": true,
                },
                "maxDepth": {
                    "type": "number",
                    "description": "Maximum directory depth to show (default: unlimited)",
                },
                "projectPath": project_path_property(),
            },
        },
        "annotations": read_only_annotations(),
    })
}
