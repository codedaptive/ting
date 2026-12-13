//! `search_definition`: the MCP definition of `search`.

use serde_json::{json, Value};

use ::tool_support::handlers::focus::scope_property;
use ::tool_support::handlers::project_path_property::project_path_property;
use ::tool_support::handlers::read_only_annotations::read_only_annotations;
use ::tool_support::tokens_saved::TOKENS_SAVED_HELP;

/// The fork's entry in its `tools` list: name, description (the fork's, then `TOKENS_SAVED_HELP`, server spec rule
/// 29), the input schema (`query`, `kind`, `limit`,
/// `scope`, `projectPath`, in that order, `query` required) and the read-only annotations. `scope: "repo"`
/// lifts the session focus for one call. The `fresh` and `checkpoint`
/// properties are not here: `ProjectTool::definition` adds them to the served schema.
pub fn search_definition() -> Value {
    json!({
        "name": "search",
        "description": format!("Quick symbol search by name. Returns locations only (no code). Use explore instead to get the actual source / understand an area in one call. {TOKENS_SAVED_HELP}"),
        "inputSchema": {
            "type": "object",
            "properties": {
                "query": {
                    "type": "string",
                    "description": "Symbol name or partial name (e.g., \"auth\", \"signIn\", \"UserService\")",
                },
                "kind": {
                    "type": "string",
                    "description": "Filter by node kind",
                    "enum": ["function", "method", "class", "interface", "type", "variable", "route", "component"],
                },
                "limit": {
                    "type": "number",
                    "description": "Maximum results (default: 10)",
                    "default": 10,
                },
                "scope": scope_property(),
                "projectPath": project_path_property(),
            },
            "required": ["query"],
        },
        "annotations": read_only_annotations(),
    })
}
